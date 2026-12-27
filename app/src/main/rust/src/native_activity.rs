//! Arquitectura 100% Nativa de Android en Rust (C ABI / ANativeActivity)
//! El motor se ejecuta en Rust y consulta los servicios de Android mediante JNI.
//!
//! Controla el ciclo de vida de ANativeActivity, renderizado directo sobre
//! ANativeWindow respetando el stride de hardware, y eventos táctiles de baja
//! latencia vía AInputQueue para controles 1:1, auto-disparo, EMP y satélites.

use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::bluetooth::{LobbyRadio, Permission, Radio};
use crate::campaign::Profile;
use crate::game::Game;
use crate::viewport::Viewport;
use std::path::PathBuf;

// ==============================================================================
// Constantes de Resolución Virtual y Temporización
// ==============================================================================
pub const VIRTUAL_WIDTH: usize = 960;
pub const VIRTUAL_HEIGHT: usize = 540;

// ==============================================================================
// Android NDK C ABI: Constantes del Sistema
// ==============================================================================
pub const ANDROID_LOG_INFO: c_int = 4;
pub const ANDROID_LOG_ERROR: c_int = 6;

pub const WINDOW_FORMAT_RGBA_8888: i32 = 1;
pub const WINDOW_FORMAT_RGBX_8888: i32 = 2;

pub const AINPUT_EVENT_TYPE_KEY: i32 = 1;
pub const AINPUT_EVENT_TYPE_MOTION: i32 = 2;

pub const AKEY_EVENT_ACTION_DOWN: i32 = 0;
pub const AKEY_EVENT_ACTION_UP: i32 = 1;
pub const AKEYCODE_BACK: i32 = 4;

pub const AMOTION_EVENT_ACTION_MASK: i32 = 0x00ff;
pub const AMOTION_EVENT_ACTION_POINTER_INDEX_MASK: i32 = 0xff00;
pub const AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT: i32 = 8;

pub const AMOTION_EVENT_ACTION_DOWN: i32 = 0;
pub const AMOTION_EVENT_ACTION_UP: i32 = 1;
pub const AMOTION_EVENT_ACTION_MOVE: i32 = 2;
pub const AMOTION_EVENT_ACTION_CANCEL: i32 = 3;
pub const AMOTION_EVENT_ACTION_POINTER_DOWN: i32 = 5;
pub const AMOTION_EVENT_ACTION_POINTER_UP: i32 = 6;

// ==============================================================================
// Android NDK C ABI: Tipos y Estructuras
// ==============================================================================

#[repr(C)]
pub struct ARect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct ANativeActivityCallbacks {
    pub on_start: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_resume: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_save_instance_state: Option<
        unsafe extern "C" fn(activity: *mut ANativeActivity, out_size: *mut usize) -> *mut c_void,
    >,
    pub on_pause: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_stop: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_destroy: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_window_focus_changed:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, has_focus: c_int)>,
    pub on_native_window_created:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, window: *mut ANativeWindow)>,
    pub on_native_window_resized:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, window: *mut ANativeWindow)>,
    pub on_native_window_redraw_needed:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, window: *mut ANativeWindow)>,
    pub on_native_window_destroyed:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, window: *mut ANativeWindow)>,
    pub on_input_queue_created:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, queue: *mut AInputQueue)>,
    pub on_input_queue_destroyed:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, queue: *mut AInputQueue)>,
    pub on_content_rect_changed:
        Option<unsafe extern "C" fn(activity: *mut ANativeActivity, rect: *const ARect)>,
    pub on_configuration_changed: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
    pub on_low_memory: Option<unsafe extern "C" fn(activity: *mut ANativeActivity)>,
}

#[repr(C)]
pub struct ANativeActivity {
    pub callbacks: *mut ANativeActivityCallbacks,
    pub vm: *mut c_void,
    pub env: *mut c_void,
    pub clazz: *mut c_void,
    pub internal_data_path: *const c_char,
    pub external_data_path: *const c_char,
    pub sdk_version: i32,
    pub instance: *mut c_void,
    pub asset_manager: *mut c_void,
    pub obb_path: *const c_char,
}

#[repr(C)]
pub struct ANativeWindow_Buffer {
    pub width: i32,
    pub height: i32,
    pub stride: i32,
    pub format: i32,
    pub bits: *mut c_void,
    pub reserved: [u32; 6],
}

#[derive(Copy, Clone, Debug)]
pub enum ANativeWindow {}
#[derive(Copy, Clone, Debug)]
pub enum AInputQueue {}
#[derive(Copy, Clone, Debug)]
pub enum AInputEvent {}

// ==============================================================================
// Android NDK C ABI: Enlaces a libandroid.so y liblog.so
// ==============================================================================
#[cfg_attr(target_os = "android", link(name = "log"))]
extern "C" {
    pub fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...) -> c_int;
}

pub const AWINDOW_FLAG_FULLSCREEN: u32 = 0x00000400;
pub const AWINDOW_FLAG_KEEP_SCREEN_ON: u32 = 0x00000080;
pub const AWINDOW_FLAG_LAYOUT_IN_SCREEN: u32 = 0x00000100;
pub const AWINDOW_FLAG_LAYOUT_NO_LIMITS: u32 = 0x00000200;
pub const AWINDOW_FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS: u32 = 0x80000000;

#[cfg_attr(target_os = "android", link(name = "android"))]
extern "C" {
    pub fn ANativeActivity_setWindowFlags(
        activity: *mut ANativeActivity,
        add_flags: u32,
        remove_flags: u32,
    );
    pub fn ANativeWindow_acquire(window: *mut ANativeWindow);
    pub fn ANativeWindow_release(window: *mut ANativeWindow);
    pub fn ANativeWindow_getWidth(window: *mut ANativeWindow) -> i32;
    pub fn ANativeWindow_getHeight(window: *mut ANativeWindow) -> i32;
    pub fn ANativeWindow_setBuffersGeometry(
        window: *mut ANativeWindow,
        width: i32,
        height: i32,
        format: i32,
    ) -> i32;
    pub fn ANativeWindow_lock(
        window: *mut ANativeWindow,
        out_buffer: *mut ANativeWindow_Buffer,
        in_out_dirty_bounds: *mut ARect,
    ) -> i32;
    pub fn ANativeWindow_unlockAndPost(window: *mut ANativeWindow) -> i32;

    pub fn AInputQueue_hasEvents(queue: *mut AInputQueue) -> i32;
    pub fn AInputQueue_getEvent(queue: *mut AInputQueue, out_event: *mut *mut AInputEvent) -> i32;
    pub fn AInputQueue_preDispatchEvent(queue: *mut AInputQueue, event: *mut AInputEvent) -> i32;
    pub fn AInputQueue_finishEvent(queue: *mut AInputQueue, event: *mut AInputEvent, handled: i32);

    pub fn AInputEvent_getType(event: *const AInputEvent) -> i32;

    pub fn AKeyEvent_getAction(key_event: *const AInputEvent) -> i32;
    pub fn AKeyEvent_getKeyCode(key_event: *const AInputEvent) -> i32;
    pub fn AKeyEvent_getRepeatCount(key_event: *const AInputEvent) -> i32;

    pub fn AMotionEvent_getAction(event: *const AInputEvent) -> i32;
    pub fn AMotionEvent_getPointerCount(event: *const AInputEvent) -> usize;
    pub fn AMotionEvent_getPointerId(event: *const AInputEvent, pointer_index: usize) -> i32;
    pub fn AMotionEvent_getX(event: *const AInputEvent, pointer_index: usize) -> f32;
    pub fn AMotionEvent_getY(event: *const AInputEvent, pointer_index: usize) -> f32;
}

// ==============================================================================
// Macros de Logging Nativo (Logcat)
// ==============================================================================
macro_rules! log_info {
    ($($arg:tt)*) => {{
        if let Ok(c_tag) = CString::new("AIRebellionNative") {
            let msg = format!($($arg)*);
            if let Ok(c_msg) = CString::new(msg) {
                if let Ok(c_fmt) = CString::new("%s") {
                    unsafe {
                        __android_log_print(ANDROID_LOG_INFO, c_tag.as_ptr(), c_fmt.as_ptr(), c_msg.as_ptr());
                    }
                }
            }
        }
    }};
}

macro_rules! log_error {
    ($($arg:tt)*) => {{
        if let Ok(c_tag) = CString::new("AIRebellionNative") {
            let msg = format!($($arg)*);
            if let Ok(c_msg) = CString::new(msg) {
                if let Ok(c_fmt) = CString::new("%s") {
                    unsafe {
                        __android_log_print(ANDROID_LOG_ERROR, c_tag.as_ptr(), c_fmt.as_ptr(), c_msg.as_ptr());
                    }
                }
            }
        }
    }};
}

// ==============================================================================
// Envoltorios Send/Sync para Punteros Crudos NDK
// ==============================================================================
#[derive(PartialEq, Eq, Debug)]
pub struct SendPtr<T>(pub *mut T);

impl<T> Copy for SendPtr<T> {}
impl<T> Clone for SendPtr<T> {
    fn clone(&self) -> Self {
        *self
    }
}
unsafe impl<T> Send for SendPtr<T> {}
unsafe impl<T> Sync for SendPtr<T> {}

type Surface = (SendPtr<ANativeWindow>, Viewport);

/// El DecorView mide la ventana física incluso cuando ANativeWindow ya
/// informa el tamaño del búfer virtual. Leer solamente desde callbacks de UI.
unsafe fn physical_viewport(activity: *mut ANativeActivity) -> Option<Viewport> {
    use jni::{errors::Result, jni_sig, jni_str, objects::JObject, JavaVM};
    let vm = JavaVM::from_raw((*activity).vm.cast());
    vm.attach_current_thread(|env| -> Result<Option<Viewport>> {
        let a = JObject::from_raw(env, (*activity).clazz.cast());
        macro_rules! get {
            ($obj:expr, $name:literal, $sig:literal) => {
                env.call_method(&$obj, jni_str!($name), jni_sig!($sig), &[])?
            };
        }
        let window = get!(a, "getWindow", "()Landroid/view/Window;").l()?;
        let decor = get!(window, "getDecorView", "()Landroid/view/View;").l()?;
        let w = get!(decor, "getWidth", "()I").i()?;
        let h = get!(decor, "getHeight", "()I").i()?;
        if w <= 0 || h <= 0 {
            return Ok(None);
        }
        let mut margins = [0; 4];
        if (*activity).sdk_version >= 28 {
            let insets = get!(
                decor,
                "getRootWindowInsets",
                "()Landroid/view/WindowInsets;"
            )
            .l()?;
            if !insets.is_null() {
                let cutout =
                    get!(insets, "getDisplayCutout", "()Landroid/view/DisplayCutout;").l()?;
                if !cutout.is_null() {
                    margins = [
                        get!(cutout, "getSafeInsetLeft", "()I").i()?,
                        get!(cutout, "getSafeInsetTop", "()I").i()?,
                        get!(cutout, "getSafeInsetRight", "()I").i()?,
                        get!(cutout, "getSafeInsetBottom", "()I").i()?,
                    ];
                }
            }
        }
        let mut viewport = Viewport::new(w, h, margins);
        let display = get!(decor, "getDisplay", "()Landroid/view/Display;").l()?;
        if !display.is_null() {
            let current = get!(display, "getRefreshRate", "()F").f()?;
            let values = get!(display, "getSupportedRefreshRates", "()[F").l()?;
            let rates = env.cast_local::<jni::objects::JFloatArray>(values)?;
            let mut hz = vec![0.; rates.len(env)?];
            rates.get_region(env, 0, &mut hz)?;
            viewport.max_hz = hz
                .into_iter()
                .fold(current, f32::max)
                .round()
                .clamp(15., 255.) as u8;
        }
        Ok(Some(viewport))
    })
    .ok()
    .flatten()
}

// ==============================================================================
// Motor Nativo: Estado y Sincronización de Hilos
// ==============================================================================
pub struct NativeEngine {
    pub running: Arc<AtomicBool>,
    pub has_focus: Arc<AtomicBool>,
    pub is_paused: Arc<AtomicBool>,
    pub audio_paused: Arc<AtomicBool>,
    window: Arc<Mutex<Option<Surface>>>,
    pub input_queue: Arc<Mutex<Option<SendPtr<AInputQueue>>>>,
    _permission: Option<Box<Permission>>,
    thread_handle: Mutex<Option<JoinHandle<()>>>,
    audio_thread_handle: Mutex<Option<JoinHandle<()>>>,
}

unsafe impl Send for NativeEngine {}
unsafe impl Sync for NativeEngine {}

impl NativeEngine {
    fn new(
        vm: jni::JavaVM,
        save_dir: Option<PathBuf>,
        bluetooth: Option<(Radio, Box<Permission>)>,
    ) -> Self {
        let (radio, permission) = bluetooth.unzip();
        let running = Arc::new(AtomicBool::new(true));
        let has_focus = Arc::new(AtomicBool::new(false));
        let is_paused = Arc::new(AtomicBool::new(false));
        let audio_paused = Arc::new(AtomicBool::new(true));
        let window = Arc::new(Mutex::new(None));
        let input_queue = Arc::new(Mutex::new(None));

        let audio_engine = Arc::new(Mutex::new(crate::audio::AudioEngine::new()));

        let t_running = Arc::clone(&running);
        let t_focus = Arc::clone(&has_focus);
        let t_paused = Arc::clone(&is_paused);
        let t_window = Arc::clone(&window);
        let t_input = Arc::clone(&input_queue);
        let t_audio = Arc::clone(&audio_engine);

        let thread_handle = thread::Builder::new()
            .name("NativeRenderThread".to_string())
            .spawn(move || {
                render_loop(
                    t_running, t_focus, t_paused, t_window, t_input, t_audio, save_dir, radio,
                );
            })
            .ok();

        let a_running = Arc::clone(&running);
        let a_audio_paused = Arc::clone(&audio_paused);
        let a_audio = Arc::clone(&audio_engine);

        let audio_thread_handle = thread::Builder::new()
            .name("NativeAudioThread".to_string())
            .spawn(move || {
                crate::audio::native_playback_loop(vm, a_running, a_audio_paused, a_audio);
            })
            .ok();

        Self {
            running,
            has_focus,
            is_paused,
            audio_paused,
            window,
            input_queue,
            _permission: permission,
            thread_handle: Mutex::new(thread_handle),
            audio_thread_handle: Mutex::new(audio_thread_handle),
        }
    }

    /// Mantiene el hilo de audio silenciado/pausado tanto en `onPause` como al perder foco
    /// (panel de notificaciones, selector de apps o diálogos del sistema).
    pub fn sync_audio_pause(&self) {
        let should_pause =
            self.is_paused.load(Ordering::SeqCst) || !self.has_focus.load(Ordering::SeqCst);
        self.audio_paused.store(should_pause, Ordering::SeqCst);
    }

    // Mantener juntos el puntero adquirido y su transformación. El render
    // nunca debe escribir en una superficie que se esté reconfigurando.
    unsafe fn update_window(&self, activity: *mut ANativeActivity, window: *mut ANativeWindow) {
        let physical = physical_viewport(activity);
        let Ok(mut slot) = self.window.lock() else {
            return;
        };
        let previous = *slot;
        let window = if window.is_null() {
            let Some((ptr, _)) = previous else { return };
            ptr.0
        } else {
            window
        };
        let same = previous.is_some_and(|(ptr, _)| ptr.0 == window);
        let viewport = physical.unwrap_or_else(|| {
            let w = ANativeWindow_getWidth(window);
            let h = ANativeWindow_getHeight(window);
            if let Some((_, last)) = previous {
                if same && (last.buffer_size() == (w, h) || w <= 0 || h <= 0) {
                    return last;
                }
            }
            Viewport::new(w, h, [0; 4])
        });
        if same && previous.is_some_and(|(_, last)| last == viewport) {
            return;
        }
        if !same {
            ANativeWindow_acquire(window);
            if let Some((old, _)) = previous {
                ANativeWindow_release(old.0);
            }
        }
        let (w, h) = viewport.buffer_size();
        if ANativeWindow_setBuffersGeometry(window, w, h, WINDOW_FORMAT_RGBA_8888) != 0 {
            ANativeWindow_setBuffersGeometry(window, 0, 0, WINDOW_FORMAT_RGBA_8888);
        }
        log_info!("Ventana {:?}, búfer {}x{}", viewport, w, h);
        *slot = Some((SendPtr(window), viewport));
    }

    pub fn destroy_window(&self, window: *mut ANativeWindow) {
        // Al bloquear self.window garantizamos que el hilo de render no esté activo en lockCanvas
        if let Ok(mut win_lock) = self.window.lock() {
            if let Some((curr_win, _)) = *win_lock {
                if curr_win.0 == window || window.is_null() {
                    *win_lock = None;
                    unsafe {
                        ANativeWindow_release(curr_win.0);
                    }
                }
            }
        }
    }

    pub fn set_input_queue(&self, queue: *mut AInputQueue) {
        if let Ok(mut q_lock) = self.input_queue.lock() {
            *q_lock = Some(SendPtr(queue));
        }
    }

    pub fn destroy_input_queue(&self, queue: *mut AInputQueue) {
        if let Ok(mut q_lock) = self.input_queue.lock() {
            if let Some(curr_q) = *q_lock {
                if curr_q.0 == queue || queue.is_null() {
                    *q_lock = None;
                }
            }
        }
    }

    pub fn shutdown(self: Box<Self>) {
        self.running.store(false, Ordering::SeqCst);

        // Desvincular ventana y cola de entrada
        if let Ok(mut win_lock) = self.window.lock() {
            if let Some((win, _)) = win_lock.take() {
                unsafe {
                    ANativeWindow_release(win.0);
                }
            }
        }
        if let Ok(mut q_lock) = self.input_queue.lock() {
            *q_lock = None;
        }

        // Esperar finalización del hilo de renderizado
        if let Ok(mut handle) = self.thread_handle.lock() {
            if let Some(th) = handle.take() {
                let _ = th.join();
            }
        }

        // Esperar finalización del hilo de audio nativo
        if let Ok(mut handle) = self.audio_thread_handle.lock() {
            if let Some(th) = handle.take() {
                let _ = th.join();
            }
        }
    }
}

// ==============================================================================
// Bucle Principal de Renderizado y Entrada (Native Game Loop)
// ==============================================================================
// El símbolo solo existe desde API 30. En Android 7–10 sigue funcionando
// el regulador por tiempo sin añadir una importación ELF obligatoria.
#[cfg(target_os = "android")]
unsafe fn request_frame_rate(window: *mut ANativeWindow, rate: u8) {
    type SetRate = unsafe extern "C" fn(*mut ANativeWindow, f32, i8) -> i32;
    #[link(name = "dl")]
    extern "C" {
        fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    static API: std::sync::OnceLock<Option<SetRate>> = std::sync::OnceLock::new();
    let api = API.get_or_init(|| {
        let handle = dlopen(c"libandroid.so".as_ptr(), 2);
        if handle.is_null() {
            return None;
        }
        let addr = dlsym(handle, c"ANativeWindow_setFrameRate".as_ptr());
        if addr.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, SetRate>(addr))
        }
    });
    if let Some(set) = api {
        set(window, rate as f32, 0);
    }
}

fn render_loop(
    running: Arc<AtomicBool>,
    has_focus: Arc<AtomicBool>,
    is_paused: Arc<AtomicBool>,
    window_arc: Arc<Mutex<Option<Surface>>>,
    input_arc: Arc<Mutex<Option<SendPtr<AInputQueue>>>>,
    audio_engine: Arc<Mutex<crate::audio::AudioEngine>>,
    save_dir: Option<PathBuf>,
    radio: Option<Radio>,
) {
    log_info!("🎮 Bucle de renderizado nativo en Rust iniciado");

    let mut game = Game::new_with_audio(VIRTUAL_WIDTH, VIRTUAL_HEIGHT, audio_engine);
    let mut saved = save_dir.as_deref().map(Profile::load).unwrap_or_default();
    game.load_profile(saved);
    game.multiplayer.installation = save_dir
        .as_deref()
        .and_then(|dir| crate::campaign::installation_id(dir).ok())
        .unwrap_or_default();
    game.set_track(crate::audio::MusicTrack::Silent);
    game.splash = crate::splash::Splash::load();
    if game.splash.is_none() {
        game.set_track(crate::audio::MusicTrack::TitleTheme);
    }
    game.multiplayer.radio = radio.map(|r| Box::new(r) as Box<dyn LobbyRadio>);
    let mut retry_save = Instant::now();
    let mut pixel_buffer = vec![0u32; VIRTUAL_WIDTH * VIRTUAL_HEIGHT];

    let mut clock = crate::timing::Clock::default();
    let mut capacity = crate::timing::MAX;
    #[cfg(target_os = "android")]
    let mut requested = None;
    let mut last_frame_instant = Instant::now();
    let mut back_down_consumed = false;
    let mut was_suspended = false;

    while running.load(Ordering::SeqCst) {
        let frame_start = Instant::now();

        // 1. Obtener ventana activa si existe (sin pánico si mutex está envenenado)
        let active_window = window_arc.lock().ok().and_then(|g| *g);

        let suspended = active_window.is_none()
            || is_paused.load(Ordering::SeqCst)
            || !has_focus.load(Ordering::SeqCst);
        if suspended {
            if !was_suspended {
                game.touch_controls.reset();
                back_down_consumed = false;
            }
            if game.multiplayer.playing {
                // Enviar la pausa antes de dormir y drenar los paquetes para que el
                // otro extremo no desconecte al abrirse el panel de notificaciones.
                game.multiplayer.pause();
                let elapsed = last_frame_instant.elapsed().as_secs_f32().min(0.1);
                game.update(elapsed);
            } else {
                game.pause_game();
            }
        }
        if was_suspended
            && !suspended
            && game.state == crate::game::GameState::MultiplayerMenu
            && !game.multiplayer.waiting
        {
            game.multiplayer.check_permission(false);
        }
        was_suspended = suspended;

        // 2. Procesar eventos táctiles y de teclado (Botón/gesto Atrás) de AInputQueue sin bloqueo
        {
            let viewport = active_window
                .map(|(_, v)| v)
                .unwrap_or_else(|| Viewport::new(960, 540, [0; 4]));
            game.renderer.viewport = Some(viewport);
            game.multiplayer.local_rate =
                crate::timing::supported(game.profile.fps.min(viewport.max_hz).min(capacity));
            let (target_virt_w, target_virt_h) = viewport.game_size();

            if (!game.multiplayer.playing || game.state == crate::game::GameState::Prologue)
                && (game.width != target_virt_w || game.height != target_virt_h)
            {
                game.touch_controls.reset();
                game.resize(target_virt_w, target_virt_h);
            }

            if let Ok(q_lock) = input_arc.lock() {
                if let Some(queue_ptr) = *q_lock {
                    let queue = queue_ptr.0;
                    unsafe {
                        while AInputQueue_hasEvents(queue) > 0 {
                            let mut event: *mut AInputEvent = std::ptr::null_mut();
                            if AInputQueue_getEvent(queue, &mut event) >= 0 && !event.is_null() {
                                // Si preDispatchEvent retorna != 0, el evento fue pre-despachado
                                // y NO se debe llamar a finishEvent sobre él.
                                if AInputQueue_preDispatchEvent(queue, event) != 0 {
                                    continue;
                                }
                                let event_type = AInputEvent_getType(event);

                                // Android puede mandar UP o CANCEL después de onPause al abrir
                                // un diálogo de permisos. Hay que acusar recibo incluso sin Surface.
                                let handled = if suspended {
                                    i32::from(event_type == AINPUT_EVENT_TYPE_MOTION)
                                } else if event_type == AINPUT_EVENT_TYPE_MOTION {
                                    handle_input_event(event, &mut game, viewport);
                                    1
                                } else if event_type == AINPUT_EVENT_TYPE_KEY {
                                    let keycode = AKeyEvent_getKeyCode(event);
                                    let action = AKeyEvent_getAction(event);
                                    if keycode == AKEYCODE_BACK {
                                        if action == AKEY_EVENT_ACTION_DOWN {
                                            if AKeyEvent_getRepeatCount(event) == 0 {
                                                let consumed = game.on_back_pressed();
                                                back_down_consumed = consumed;
                                                if consumed {
                                                    1
                                                } else {
                                                    0
                                                }
                                            } else if back_down_consumed {
                                                1
                                            } else {
                                                0
                                            }
                                        } else if action == AKEY_EVENT_ACTION_UP {
                                            let res = if back_down_consumed { 1 } else { 0 };
                                            back_down_consumed = false;
                                            res
                                        } else {
                                            0
                                        }
                                    } else {
                                        // Permitir que Android procese teclas de sistema (Volumen, etc.)
                                        0
                                    }
                                } else {
                                    0
                                };

                                AInputQueue_finishEvent(queue, event, handled);
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // 3. Dormir solo después de drenar la entrada. No tocar la superficie en pausa.
        if suspended || is_paused.load(Ordering::SeqCst) || !has_focus.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(if active_window.is_none() {
                100
            } else {
                33
            }));
            clock = crate::timing::Clock::default();
            last_frame_instant = Instant::now();
            #[cfg(target_os = "android")]
            {
                requested = None;
            }
            continue;
        }
        let Some((window, viewport)) = active_window else {
            continue;
        };
        let win = window.0;

        // 4. Actualizar simulación física y lógica de juego
        let now = Instant::now();
        let dt = now
            .duration_since(last_frame_instant)
            .as_secs_f32()
            .clamp(0.0001, 0.25);
        last_frame_instant = now;

        game.advance_frame(&mut clock, dt);
        let preference = game.profile.fps.min(viewport.max_hz);
        let fps = if game.multiplayer.playing {
            game.multiplayer.common_rate.min(preference)
        } else {
            preference
        };
        let target_frame_duration = Duration::from_secs_f64(1. / fps.max(1) as f64);
        if game.profile != saved && now >= retry_save {
            if let Some(dir) = &save_dir {
                match game.profile.save(dir) {
                    Ok(()) => saved = game.profile,
                    Err(e) => {
                        log_error!("No se pudo guardar la campaña: {}", e);
                        retry_save = now + Duration::from_secs(5);
                    }
                }
            }
        }

        // 5. Rasterizar el fotograma completo a pixel_buffer ARGB8888
        let required_len = game.width * game.height;
        if pixel_buffer.len() != required_len {
            pixel_buffer.resize(required_len, 0);
        }
        game.render(&mut pixel_buffer);

        // Bloquear ANativeWindow y copiar directamente los píxeles respetando el stride.
        let mut posted = false;
        if let Ok(win_lock) = window_arc.lock() {
            if let Some((curr_win, current)) = *win_lock {
                if curr_win.0 == win && current == viewport {
                    unsafe {
                        #[cfg(target_os = "android")]
                        if requested != Some((win, fps)) {
                            request_frame_rate(win, fps);
                            requested = Some((win, fps));
                        }
                        let mut out_buffer: ANativeWindow_Buffer = std::mem::zeroed();
                        let lock_res =
                            ANativeWindow_lock(win, &mut out_buffer, std::ptr::null_mut());
                        if lock_res == 0 {
                            let valid = !out_buffer.bits.is_null()
                                && matches!(
                                    out_buffer.format,
                                    WINDOW_FORMAT_RGBA_8888 | WINDOW_FORMAT_RGBX_8888
                                )
                                && out_buffer.width > 0
                                && out_buffer.height > 0
                                && out_buffer.stride >= out_buffer.width;
                            if valid {
                                let stride = out_buffer.stride as usize;
                                // ANativeWindow garantiza height filas de stride píxeles.
                                let dst = std::slice::from_raw_parts_mut(
                                    out_buffer.bits.cast::<u32>(),
                                    stride * out_buffer.height as usize,
                                );
                                viewport.blit(
                                    &pixel_buffer,
                                    game.width,
                                    dst,
                                    out_buffer.width as usize,
                                    stride,
                                );
                            }
                            // Cada lock correcto necesita su unlock, incluso al cambiar de formato.
                            posted = ANativeWindow_unlockAndPost(win) == 0 && valid;
                        }
                    }
                }
            }
        }

        if posted && has_focus.load(Ordering::SeqCst) && !is_paused.load(Ordering::SeqCst) {
            game.frame_presented(dt);
        }

        // 6. Limitar únicamente la presentación. El tiempo de espera no
        // representa carga del teléfono ni modifica los pasos de red.
        let elapsed = frame_start.elapsed();
        if let Some(measured) = clock.sample(dt, elapsed.as_secs_f32()) {
            capacity = measured;
        }
        if elapsed < target_frame_duration {
            thread::sleep(target_frame_duration - elapsed);
        }
    }

    log_info!("🛑 Bucle de renderizado nativo finalizado");
}

// ==============================================================================
// Procesamiento de Eventos Táctiles Nativos (AInputQueue -> touch_controls)
// ==============================================================================
unsafe fn handle_input_event(event: *mut AInputEvent, game: &mut Game, viewport: Viewport) {
    let action_full = AMotionEvent_getAction(event);
    let action = action_full & AMOTION_EVENT_ACTION_MASK;
    let pointer_index = ((action_full & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK)
        >> AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT) as usize;

    match action {
        AMOTION_EVENT_ACTION_DOWN | AMOTION_EVENT_ACTION_POINTER_DOWN => {
            let count = AMotionEvent_getPointerCount(event);
            if pointer_index < count {
                let pointer_id = AMotionEvent_getPointerId(event, pointer_index);
                let raw_x = AMotionEvent_getX(event, pointer_index);
                let raw_y = AMotionEvent_getY(event, pointer_index);
                // Los márgenes exteriores no inician gestos. MOVE y UP se
                // siguen enviando al salir del área para poder soltar el dedo.
                if !viewport
                    .content_rect(game.width, game.height)
                    .contains(raw_x, raw_y)
                {
                    return;
                }
                let (x, y) = viewport.touch(raw_x, raw_y, game.width, game.height);

                game.on_touch_down(pointer_id, x, y);
            }
        }

        AMOTION_EVENT_ACTION_MOVE => {
            let count = AMotionEvent_getPointerCount(event);
            for i in 0..count {
                let pointer_id = AMotionEvent_getPointerId(event, i);
                let raw_x = AMotionEvent_getX(event, i);
                let raw_y = AMotionEvent_getY(event, i);
                let (x, y) = viewport.touch(raw_x, raw_y, game.width, game.height);

                game.on_touch_move(pointer_id, x, y);
            }
        }

        AMOTION_EVENT_ACTION_UP | AMOTION_EVENT_ACTION_POINTER_UP => {
            let count = AMotionEvent_getPointerCount(event);
            if pointer_index < count {
                let pointer_id = AMotionEvent_getPointerId(event, pointer_index);
                let raw_x = AMotionEvent_getX(event, pointer_index);
                let raw_y = AMotionEvent_getY(event, pointer_index);
                let (x, y) = viewport.touch(raw_x, raw_y, game.width, game.height);

                game.on_touch_up(pointer_id, x, y);
            }
        }

        AMOTION_EVENT_ACTION_CANCEL => {
            game.touch_controls.reset();
        }

        _ => {}
    }
}

// ==============================================================================
// Callbacks C ABI de ANativeActivity
// ==============================================================================
unsafe fn get_engine<'a>(activity: *mut ANativeActivity) -> Option<&'a NativeEngine> {
    if activity.is_null() || (*activity).instance.is_null() {
        None
    } else {
        Some(&*((*activity).instance as *mut NativeEngine))
    }
}

/// Configuración de Pantalla Completa Inmersiva y Ocultación de Botones Virtuales
/// Con soporte y protección desde Android API 24 (Android 7.0) hasta API 37 (Android 17)
pub unsafe fn apply_immersive_fullscreen(activity: *mut ANativeActivity) {
    if activity.is_null() {
        return;
    }

    // 1. Configurar banderas de ventana NDK nativas
    let add_flags = AWINDOW_FLAG_FULLSCREEN
        | AWINDOW_FLAG_KEEP_SCREEN_ON
        | AWINDOW_FLAG_LAYOUT_IN_SCREEN
        | AWINDOW_FLAG_LAYOUT_NO_LIMITS
        | AWINDOW_FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS;
    ANativeActivity_setWindowFlags(activity, add_flags, 0);

    // 2. Invocación JNI en el hilo de UI para ocultar barra de navegación (botones virtuales) y barra de estado
    let env_ptr = (*activity).env as *mut *const jni::sys::JNINativeInterface_;
    if env_ptr.is_null() {
        return;
    }
    let env = env_ptr;
    let iface = *env;

    let get_object_class = (*iface).v1_1.GetObjectClass;
    let get_method_id = (*iface).v1_1.GetMethodID;
    let call_object_method = (*iface).v1_1.CallObjectMethod;
    let call_void_method = (*iface).v1_1.CallVoidMethod;
    let exception_check = (*iface).v1_2.ExceptionCheck;
    let exception_clear = (*iface).v1_1.ExceptionClear;
    let delete_local_ref = (*iface).v1_1.DeleteLocalRef;

    let c_get_window = CString::new("getWindow").unwrap();
    let c_sig_window = CString::new("()Landroid/view/Window;").unwrap();
    let c_get_decor = CString::new("getDecorView").unwrap();
    let c_sig_decor = CString::new("()Landroid/view/View;").unwrap();
    let c_set_sys_ui = CString::new("setSystemUiVisibility").unwrap();
    let c_sig_set_sys_ui = CString::new("(I)V").unwrap();

    let act_class = get_object_class(env, (*activity).clazz as jni::sys::jobject);
    if act_class.is_null() {
        return;
    }

    let get_window_mid =
        get_method_id(env, act_class, c_get_window.as_ptr(), c_sig_window.as_ptr());
    delete_local_ref(env, act_class);
    if get_window_mid.is_null() {
        if exception_check(env) {
            exception_clear(env);
        }
        return;
    }

    let window_obj =
        call_object_method(env, (*activity).clazz as jni::sys::jobject, get_window_mid);
    if window_obj.is_null() {
        if exception_check(env) {
            exception_clear(env);
        }
        return;
    }

    let window_class = get_object_class(env, window_obj);
    if window_class.is_null() {
        delete_local_ref(env, window_obj);
        return;
    }

    let get_decor_mid = get_method_id(
        env,
        window_class,
        c_get_decor.as_ptr(),
        c_sig_decor.as_ptr(),
    );
    if !get_decor_mid.is_null() {
        let decor_obj = call_object_method(env, window_obj, get_decor_mid);
        if !decor_obj.is_null() {
            let decor_class = get_object_class(env, decor_obj);
            if !decor_class.is_null() {
                let set_sys_ui_mid = get_method_id(
                    env,
                    decor_class,
                    c_set_sys_ui.as_ptr(),
                    c_sig_set_sys_ui.as_ptr(),
                );
                if !set_sys_ui_mid.is_null() {
                    // Flags de Inmersión Completa (SYSTEM_UI_FLAG_...):
                    // LAYOUT_STABLE (256) | LAYOUT_HIDE_NAVIGATION (512) | LAYOUT_FULLSCREEN (1024)
                    // HIDE_NAVIGATION (2, oculta botones virtuales) | FULLSCREEN (4, oculta estado)
                    // IMMERSIVE_STICKY (4096, oculta automáticamente tras interacción) = 5894 (0x1706)
                    let flags: jni::sys::jint = 5894;
                    call_void_method(env, decor_obj, set_sys_ui_mid, flags);
                    if exception_check(env) {
                        exception_clear(env);
                    }
                }
                delete_local_ref(env, decor_class);
            }
            delete_local_ref(env, decor_obj);
        }
    }

    // Para Android 11 (API 30) hasta Android 17 (API 37):
    // Utilizar WindowInsetsController además de setSystemUiVisibility
    let sdk_ver = (*activity).sdk_version;
    if sdk_ver >= 30 {
        // window.setDecorFitsSystemWindows(false)
        let c_set_fits = CString::new("setDecorFitsSystemWindows").unwrap();
        let c_sig_set_fits = CString::new("(Z)V").unwrap();
        let set_fits_mid = get_method_id(
            env,
            window_class,
            c_set_fits.as_ptr(),
            c_sig_set_fits.as_ptr(),
        );
        if !set_fits_mid.is_null() {
            let fits_val: c_int = 0;
            call_void_method(env, window_obj, set_fits_mid, fits_val);
            if exception_check(env) {
                exception_clear(env);
            }
        }

        // window.getInsetsController()
        let c_get_controller = CString::new("getInsetsController").unwrap();
        let c_sig_controller = CString::new("()Landroid/view/WindowInsetsController;").unwrap();
        let get_controller_mid = get_method_id(
            env,
            window_class,
            c_get_controller.as_ptr(),
            c_sig_controller.as_ptr(),
        );
        if !get_controller_mid.is_null() {
            let controller_obj = call_object_method(env, window_obj, get_controller_mid);
            if !controller_obj.is_null() {
                let controller_class = get_object_class(env, controller_obj);
                if !controller_class.is_null() {
                    // controller.hide(WindowInsets.Type.systemBars() = 7)
                    let c_hide = CString::new("hide").unwrap();
                    let c_sig_hide = CString::new("(I)V").unwrap();
                    let hide_mid =
                        get_method_id(env, controller_class, c_hide.as_ptr(), c_sig_hide.as_ptr());
                    if !hide_mid.is_null() {
                        let sys_bars: jni::sys::jint = 7;
                        call_void_method(env, controller_obj, hide_mid, sys_bars);
                        if exception_check(env) {
                            exception_clear(env);
                        }
                    }

                    // controller.setSystemBarsBehavior(BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE = 2)
                    let c_set_behavior = CString::new("setSystemBarsBehavior").unwrap();
                    let c_sig_behavior = CString::new("(I)V").unwrap();
                    let set_behavior_mid = get_method_id(
                        env,
                        controller_class,
                        c_set_behavior.as_ptr(),
                        c_sig_behavior.as_ptr(),
                    );
                    if !set_behavior_mid.is_null() {
                        let behavior_val: jni::sys::jint = 2;
                        call_void_method(env, controller_obj, set_behavior_mid, behavior_val);
                        if exception_check(env) {
                            exception_clear(env);
                        }
                    }

                    delete_local_ref(env, controller_class);
                }
                delete_local_ref(env, controller_obj);
            }
        }
    }

    delete_local_ref(env, window_class);
    delete_local_ref(env, window_obj);
    if exception_check(env) {
        exception_clear(env);
    }
}

unsafe extern "C" fn on_start(_activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onStart");
}

unsafe extern "C" fn on_resume(activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onResume");
    apply_immersive_fullscreen(activity);
    if let Some(engine) = get_engine(activity) {
        engine.is_paused.store(false, Ordering::SeqCst);
        engine.sync_audio_pause();
    }
}

unsafe extern "C" fn on_save_instance_state(
    _activity: *mut ANativeActivity,
    out_size: *mut usize,
) -> *mut c_void {
    log_info!("ANativeActivity::onSaveInstanceState");
    if !out_size.is_null() {
        *out_size = 0;
    }
    std::ptr::null_mut()
}

unsafe extern "C" fn on_pause(activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onPause");
    if let Some(engine) = get_engine(activity) {
        engine.is_paused.store(true, Ordering::SeqCst);
        engine.sync_audio_pause();
    }
}

unsafe extern "C" fn on_stop(activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onStop");
    if let Some(engine) = get_engine(activity) {
        engine.is_paused.store(true, Ordering::SeqCst);
        engine.sync_audio_pause();
    }
}

unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onDestroy");
    if activity.is_null() || (*activity).instance.is_null() {
        return;
    }
    let engine = Box::from_raw((*activity).instance as *mut NativeEngine);
    (*activity).instance = std::ptr::null_mut();
    engine.shutdown();
}

unsafe extern "C" fn on_window_focus_changed(activity: *mut ANativeActivity, has_focus: c_int) {
    log_info!(
        "ANativeActivity::onWindowFocusChanged(hasFocus={})",
        has_focus
    );
    if has_focus != 0 && !activity.is_null() {
        apply_immersive_fullscreen(activity);
    }
    if let Some(engine) = get_engine(activity) {
        if has_focus != 0 {
            engine.update_window(activity, std::ptr::null_mut());
        }
        engine.has_focus.store(has_focus != 0, Ordering::SeqCst);
        engine.sync_audio_pause();
    }
}

unsafe extern "C" fn on_native_window_created(
    activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    log_info!("ANativeActivity::onNativeWindowCreated({:p})", window);
    if let Some(engine) = get_engine(activity) {
        engine.update_window(activity, window);
    }
}

unsafe extern "C" fn on_native_window_resized(
    activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    log_info!("ANativeActivity::onNativeWindowResized({:p})", window);
    if let Some(engine) = get_engine(activity) {
        engine.update_window(activity, window);
    }
}

unsafe extern "C" fn on_native_window_redraw_needed(
    _activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    log_info!("ANativeActivity::onNativeWindowRedrawNeeded({:p})", window);
}

unsafe extern "C" fn on_native_window_destroyed(
    activity: *mut ANativeActivity,
    window: *mut ANativeWindow,
) {
    log_info!("ANativeActivity::onNativeWindowDestroyed({:p})", window);
    if let Some(engine) = get_engine(activity) {
        engine.destroy_window(window);
    }
}

unsafe extern "C" fn on_input_queue_created(
    activity: *mut ANativeActivity,
    queue: *mut AInputQueue,
) {
    log_info!("ANativeActivity::onInputQueueCreated({:p})", queue);
    if let Some(engine) = get_engine(activity) {
        engine.set_input_queue(queue);
    }
}

unsafe extern "C" fn on_input_queue_destroyed(
    activity: *mut ANativeActivity,
    queue: *mut AInputQueue,
) {
    log_info!("ANativeActivity::onInputQueueDestroyed({:p})", queue);
    if let Some(engine) = get_engine(activity) {
        engine.destroy_input_queue(queue);
    }
}

unsafe extern "C" fn on_content_rect_changed(activity: *mut ANativeActivity, _rect: *const ARect) {
    if let Some(engine) = get_engine(activity) {
        engine.update_window(activity, std::ptr::null_mut());
    }
}

unsafe extern "C" fn on_configuration_changed(_activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onConfigurationChanged");
}

unsafe extern "C" fn on_low_memory(_activity: *mut ANativeActivity) {
    log_info!("ANativeActivity::onLowMemory");
}

// ==============================================================================
// Punto de Entrada Nativo Principal: ANativeActivity_onCreate
// ==============================================================================
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut ANativeActivity,
    _saved_state: *mut c_void,
    _saved_state_size: usize,
) {
    log_info!("🚀 ANativeActivity_onCreate: Inicializando arquitectura 100% nativa en Rust");

    if activity.is_null() || (*activity).callbacks.is_null() {
        log_error!("❌ Error fatal: Puntero activity o callbacks nulo en ANativeActivity_onCreate");
        return;
    }

    // Configurar pantalla completa inmersiva y ocultación de botones virtuales (API 24..37)
    apply_immersive_fullscreen(activity);

    let callbacks = &mut *(*activity).callbacks;
    callbacks.on_start = Some(on_start);
    callbacks.on_resume = Some(on_resume);
    callbacks.on_save_instance_state = Some(on_save_instance_state);
    callbacks.on_pause = Some(on_pause);
    callbacks.on_stop = Some(on_stop);
    callbacks.on_destroy = Some(on_destroy);
    callbacks.on_window_focus_changed = Some(on_window_focus_changed);
    callbacks.on_native_window_created = Some(on_native_window_created);
    callbacks.on_native_window_resized = Some(on_native_window_resized);
    callbacks.on_native_window_redraw_needed = Some(on_native_window_redraw_needed);
    callbacks.on_native_window_destroyed = Some(on_native_window_destroyed);
    callbacks.on_input_queue_created = Some(on_input_queue_created);
    callbacks.on_input_queue_destroyed = Some(on_input_queue_destroyed);
    callbacks.on_content_rect_changed = Some(on_content_rect_changed);
    callbacks.on_configuration_changed = Some(on_configuration_changed);
    callbacks.on_low_memory = Some(on_low_memory);

    let path = (*activity).internal_data_path;
    let save_dir = if path.is_null() {
        None
    } else {
        std::ffi::CStr::from_ptr(path)
            .to_str()
            .ok()
            .map(PathBuf::from)
    };
    let engine = NativeEngine::new(
        jni::JavaVM::from_raw((*activity).vm.cast()),
        save_dir,
        Radio::init(activity),
    );
    (*activity).instance = Box::into_raw(Box::new(engine)) as *mut c_void;

    log_info!("✅ ANativeActivity_onCreate configurado con éxito. Motor nativo listo.");
}
