//! Transporte Android clásico. Un canal RFCOMM seguro por plaza. El puente Java
//! descubre, solicita visibilidad y lanza la vinculación del sistema; los sockets
//! y las llamadas JNI bloqueantes viven fuera del juego.
use crate::native_activity::ANativeActivity;
use jni::{
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JString},
    refs::Global,
    Env, JValue, JavaVM,
};
use std::{
    ffi::c_void,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        mpsc::{self, Receiver, SyncSender, TryRecvError},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

pub type Frame = [u8; 40];
type Object = Global<JObject<'static>>;
type Sockets = Arc<Mutex<Option<Vec<Object>>>>;

const CONNECT_ATTEMPTS: usize = 8;
const LISTEN_ATTEMPTS: usize = 6;
const RETRY_DELAY: Duration = Duration::from_millis(350);

macro_rules! call {
    ($env:expr,$obj:expr,$name:literal,$sig:literal $(,$arg:expr)*) => {
        $env.call_method($obj,jni_str!($name),jni_sig!($sig),&[$($arg),*])?
    }
}

#[cfg_attr(target_os = "android", link(name = "android"))]
extern "C" {
    fn ALooper_forThread() -> *mut c_void;
    fn ALooper_addFd(
        looper: *mut c_void,
        fd: i32,
        id: i32,
        events: i32,
        callback: unsafe extern "C" fn(i32, i32, *mut c_void) -> i32,
        data: *mut c_void,
    ) -> i32;
    fn ALooper_removeFd(looper: *mut c_void, fd: i32) -> i32;
}

// El Looper de la actividad es el único que muestra los diálogos de Android.
pub struct Permission {
    reader: UnixStream,
    vm: JavaVM,
    activity: Arc<Object>,
    api: i32,
}
impl Drop for Permission {
    fn drop(&mut self) {
        unsafe {
            ALooper_removeFd(ALooper_forThread(), self.reader.as_raw_fd());
        }
    }
}
unsafe extern "C" fn request(_fd: i32, _events: i32, user: *mut c_void) -> i32 {
    let state = &*(user as *const Permission);
    let mut message = [0];
    if (&state.reader).read(&mut message).ok() != Some(1) {
        return 0;
    }
    let result = state.vm.attach_current_thread(|env| -> Result<()> {
        if message[0] == Dialog::Enable as u8 {
            let action = env.new_string("android.bluetooth.adapter.action.REQUEST_ENABLE")?;
            let intent = env.new_object(
                jni_str!("android/content/Intent"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&action)],
            )?;
            call!(
                env,
                &*state.activity,
                "startActivityForResult",
                "(Landroid/content/Intent;I)V",
                JValue::Object(&intent),
                JValue::Int(95)
            );
            return Ok(());
        }
        let names: &[&str] = if state.api >= 31 {
            &[
                "android.permission.BLUETOOTH_SCAN",
                "android.permission.BLUETOOTH_CONNECT",
                "android.permission.BLUETOOTH_ADVERTISE",
            ]
        } else {
            &[
                "android.permission.ACCESS_FINE_LOCATION",
                "android.permission.ACCESS_COARSE_LOCATION",
            ]
        };
        let mut permissions = Vec::with_capacity(names.len());
        for name in names {
            permissions.push(env.new_string(*name)?);
        }
        let array = env.new_object_array(
            permissions.len() as i32,
            jni_str!("java/lang/String"),
            &permissions[0],
        )?;
        for (i, permission) in permissions.iter().enumerate() {
            array.set_element(env, i, permission)?;
        }
        call!(
            env,
            &*state.activity,
            "requestPermissions",
            "([Ljava/lang/String;I)V",
            JValue::Object(&array),
            JValue::Int(94)
        );
        Ok(())
    });
    if let Err(error) = result {
        let text = format!("Error al solicitar diálogo Bluetooth: {error:?}");
        let _ = state.vm.attach_current_thread(|env| -> Result<()> {
            log_jni(env, &text);
            Ok(())
        });
    }
    1
}

pub struct Radio {
    vm: JavaVM,
    activity: Arc<Object>,
    bridge: Object,
    writer: UnixStream,
    api: i32,
    paired: Vec<(String, Object, bool)>,
    index: usize,
}

impl Drop for Radio {
    fn drop(&mut self) {
        let _ = self.vm.attach_current_thread(|env| -> Result<()> {
            if env
                .call_method(&self.bridge, jni_str!("close"), jni_sig!("()V"), &[])
                .is_err()
            {
                log_jni(env, "Error al cerrar BluetoothBridge");
            }
            Ok(())
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Connect,
    Enable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unsupported,
    Cancelled,
    Starting,
    Permission,
    Off,
    Ready,
}

/// La sala puede comprobar el flujo completo con canales en memoria sin una JVM.
pub trait LobbyRadio: Send {
    fn prompt(&mut self, dialog: Dialog) -> bool;
    fn refresh(&mut self) -> Result<Status>;
    fn next(&mut self);
    fn device(&self) -> Option<&str>;
    fn bonded(&self) -> bool {
        self.device().is_some()
    }
    fn has_new_bond(&self) -> bool {
        false
    }
    fn begin(&mut self, _host: bool) {}
    fn stop(&mut self) {}
    fn open(&self, slot: usize, host: bool) -> Option<Link>;
}

impl Radio {
    fn clear_pending_exception(&self) {
        let _ = self.vm.attach_current_thread(|env| -> Result<()> {
            clear_exception(env);
            Ok(())
        });
    }

    /// El callback y el destructor de Permission se ejecutan en el mismo hilo principal.
    pub unsafe fn init(a: *mut ANativeActivity) -> Option<(Self, Box<Permission>)> {
        let looper = ALooper_forThread();
        if looper.is_null() {
            return None;
        }
        let vm = JavaVM::from_raw((*a).vm.cast());
        let init_result = vm.attach_current_thread(|env| -> Result<(Arc<Object>, Object)> {
            let activity_obj = JObject::from_raw(env, (*a).clazz.cast());
            // La clase de la aplicación vive en el cargador de la actividad,
            // no en el cargador del sistema de NativeActivity.
            let loader = call!(
                env,
                &activity_obj,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;"
            )
            .l()?;
            let class_name = env.new_string("com.diamon.iarebellion.BluetoothBridge")?;
            let class = call!(
                env,
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                JValue::Object(&class_name)
            )
            .l()?;
            let bridge_obj = call!(env, &class, "newInstance", "()Ljava/lang/Object;").l()?;
            let _ = call!(
                env,
                &bridge_obj,
                "init",
                "(Landroid/app/Activity;)V",
                JValue::Object(&activity_obj)
            );
            Ok((
                Arc::new(env.new_global_ref(activity_obj)?),
                env.new_global_ref(bridge_obj)?,
            ))
        });
        let (activity, bridge) = match init_result {
            Ok(value) => value,
            Err(error) => {
                let message = format!("No se pudo iniciar BluetoothBridge: {error:?}");
                let _ = vm.attach_current_thread(|env| -> Result<()> {
                    log_jni(env, &message);
                    Ok(())
                });
                return None;
            }
        };
        let (reader, writer) = UnixStream::pair().ok()?;
        let mut state = Box::new(Permission {
            reader,
            vm: vm.clone(),
            activity: activity.clone(),
            api: (*a).sdk_version,
        });
        if ALooper_addFd(
            looper,
            state.reader.as_raw_fd(),
            -1,
            1,
            request,
            (&mut *state as *mut Permission).cast(),
        ) != 1
        {
            return None;
        }
        Some((
            Self {
                vm,
                activity,
                bridge,
                writer,
                api: (*a).sdk_version,
                paired: vec![],
                index: 0,
            },
            state,
        ))
    }
}

fn service_uuid<'a>(env: &mut Env<'a>, slot: usize) -> Result<JObject<'a>> {
    let text = env.new_string(format!("876f5ff0-f65e-409c-a6f7-a6a093fedb0{slot}"))?;
    env.call_static_method(
        jni_str!("java/util/UUID"),
        jni_str!("fromString"),
        jni_sig!("(Ljava/lang/String;)Ljava/util/UUID;"),
        &[JValue::Object(&text)],
    )?
    .l()
}

impl LobbyRadio for Radio {
    fn prompt(&mut self, dialog: Dialog) -> bool {
        self.writer.write_all(&[dialog as u8]).is_ok()
    }

    fn refresh(&mut self) -> Result<Status> {
        self.paired.clear();
        self.index = 0;
        let result = self.vm.attach_current_thread(|env| -> Result<Status> {
            let a = adapter(env, &self.activity)?;
            if a.is_null() {
                return Ok(Status::Unsupported);
            }
            if self.api >= 31 {
                for permission in [
                    "android.permission.BLUETOOTH_CONNECT",
                    "android.permission.BLUETOOTH_SCAN",
                    "android.permission.BLUETOOTH_ADVERTISE",
                ] {
                    if !has_permission(env, &self.activity, permission)? {
                        return Ok(Status::Permission);
                    }
                }
            } else if !has_permission(
                env,
                &self.activity,
                "android.permission.ACCESS_FINE_LOCATION",
            )? {
                return Ok(Status::Permission);
            }
            match call!(env, &a, "getState", "()I").i()? {
                11 => return Ok(Status::Starting), // STATE_TURNING_ON
                12 => {}                           // STATE_ON
                _ => return Ok(Status::Off),
            }
            let count = call!(env, &self.bridge, "refreshDevices", "()I").i()?;
            for i in 0..count.max(0) {
                env.with_local_frame(16, |env| -> Result<()> {
                    let dev = call!(
                        env,
                        &self.bridge,
                        "deviceAt",
                        "(I)Landroid/bluetooth/BluetoothDevice;",
                        JValue::Int(i)
                    )
                    .l()?;
                    if dev.is_null() {
                        return Ok(());
                    }
                    let bonded = call!(
                        env,
                        &self.bridge,
                        "isBonded",
                        "(Landroid/bluetooth/BluetoothDevice;)Z",
                        JValue::Object(&dev)
                    )
                    .z()?;
                    let label = device_label(env, &dev);
                    self.paired.push((label, env.new_global_ref(dev)?, bonded));
                    Ok(())
                })?;
            }
            self.index = call!(env, &self.bridge, "selectedIndex", "()I").i()? as usize;
            if call!(env, &self.bridge, "pairingCancelled", "()Z").z()? {
                return Ok(Status::Cancelled);
            }
            Ok(Status::Ready)
        });
        if result.is_err() {
            self.clear_pending_exception();
        }
        result
    }

    fn next(&mut self) {
        self.index = (self.index + 1) % (self.paired.len() + 1);
        let _ = self.vm.attach_current_thread(|env| -> Result<()> {
            call!(
                env,
                &self.bridge,
                "selectDevice",
                "(I)V",
                JValue::Int(self.index as i32)
            );
            Ok(())
        });
    }

    fn device(&self) -> Option<&str> {
        self.paired.get(self.index).map(|p| p.0.as_str())
    }

    fn bonded(&self) -> bool {
        self.paired.get(self.index).is_some_and(|p| p.2)
    }

    fn has_new_bond(&self) -> bool {
        self.vm
            .attach_current_thread(|env| -> Result<bool> {
                call!(env, &self.bridge, "hasNewBond", "()Z").z()
            })
            .unwrap_or(false)
    }

    fn begin(&mut self, host: bool) {
        let _ = self.vm.attach_current_thread(|env| -> Result<()> {
            if env
                .call_method(
                    &self.bridge,
                    jni_str!("startSession"),
                    jni_sig!("(Z)V"),
                    &[JValue::Bool(host)],
                )
                .is_err()
            {
                log_jni(env, "Error al iniciar la sesión Bluetooth");
            }
            Ok(())
        });
    }

    fn stop(&mut self) {
        let _ = self.vm.attach_current_thread(|env| -> Result<()> {
            if env
                .call_method(&self.bridge, jni_str!("stopSession"), jni_sig!("()V"), &[])
                .is_err()
            {
                log_jni(env, "Error al detener la sesión Bluetooth");
            }
            Ok(())
        });
    }

    fn open(&self, slot: usize, host: bool) -> Option<Link> {
        let peer = if host {
            None
        } else {
            let dev = &self.paired.get(self.index)?.1;
            match self
                .vm
                .attach_current_thread(|env| -> Result<Object> { env.new_global_ref(dev) })
            {
                Ok(value) => Some(value),
                Err(_) => {
                    self.clear_pending_exception();
                    return None;
                }
            }
        };
        let vm = self.vm.clone();
        let sockets = Arc::new(Mutex::new(Some(vec![])));
        let handles = Arc::clone(&sockets);
        let (out, rx) = mpsc::sync_channel::<Frame>(60);
        let (tx, incoming) = mpsc::sync_channel::<Frame>(120);
        let thread_vm = vm.clone();
        let activity = self.activity.clone();
        let spawned = thread::Builder::new()
            .name(format!("RFCOMM P{}", slot + 1))
            .spawn(move || {
                let outcome = thread_vm.attach_current_thread(|env| -> Result<()> {
                    let socket = if let Some(dev) = peer {
                        cancel_discovery(env, &activity);
                        let mut connected = None;
                        for attempt in 0..CONNECT_ATTEMPTS {
                            if cancelled(&handles) {
                                return Ok(());
                            }
                            // El servidor deja de anunciar el canal cuando acepta una
                            // conexión. Si la plaza preferida está ocupada, probar las otras.
                            let channel = 1 + (slot - 1 + attempt) % 3;
                            let uuid = service_uuid(env, channel)?;
                            let sock = match env.call_method(
                                &dev,
                                jni_str!("createRfcommSocketToServiceRecord"),
                                jni_sig!("(Ljava/util/UUID;)Landroid/bluetooth/BluetoothSocket;"),
                                &[JValue::Object(&uuid)],
                            ) {
                                Ok(value) => match value.l() {
                                    Ok(sock) if !sock.is_null() => sock,
                                    Ok(_) => {
                                        log_jni(
                                            env,
                                            &format!(
                                                "Socket RFCOMM nulo P{} (intento {})",
                                                slot + 1,
                                                attempt + 1
                                            ),
                                        );
                                        thread::sleep(RETRY_DELAY);
                                        continue;
                                    }
                                    Err(_) => {
                                        clear_exception(env);
                                        log_jni(
                                            env,
                                            &format!(
                                                "No se pudo crear el socket RFCOMM P{} (intento {})",
                                                slot + 1,
                                                attempt + 1
                                            ),
                                        );
                                        thread::sleep(RETRY_DELAY);
                                        continue;
                                    }
                                },
                                Err(_) => {
                                    clear_exception(env);
                                    log_jni(
                                        env,
                                        &format!(
                                            "No se pudo crear el socket RFCOMM P{} (intento {})",
                                            slot + 1,
                                            attempt + 1
                                        ),
                                    );
                                    thread::sleep(RETRY_DELAY);
                                    continue;
                                }
                            };
                            if !register(env, &handles, &sock)? {
                                return Ok(());
                            }
                            if env
                                .call_method(&sock, jni_str!("connect"), jni_sig!("()V"), &[])
                                .is_ok()
                            {
                                connected = Some(sock);
                                break;
                            }
                            clear_exception(env);
                            close_object(env, &sock);
                            if cancelled(&handles) {
                                return Ok(());
                            }
                            log_jni(
                                env,
                                &format!(
                                    "Conexión RFCOMM P{} fallida (intento {}/{})",
                                    slot + 1,
                                    attempt + 1,
                                    CONNECT_ATTEMPTS
                                ),
                            );
                            thread::sleep(RETRY_DELAY);
                        }
                        match connected {
                            Some(sock) => sock,
                            None => {
                                log_jni(
                                    env,
                                    &format!(
                                        "Se agotaron los reintentos de conexión P{}",
                                        slot + 1
                                    ),
                                );
                                return Ok(());
                            }
                        }
                    } else {
                        let uuid = service_uuid(env, slot)?;
                        let label = env.new_string(format!("IA Rebellion P{}", slot + 1))?;
                        let mut accepted = None;
                        for attempt in 0..LISTEN_ATTEMPTS {
                            if cancelled(&handles) {
                                return Ok(());
                            }
                            let a = match adapter(env, &activity) {
                                Ok(a) if !a.is_null() => a,
                                Ok(_) => {
                                    log_jni(env, "BluetoothAdapter no disponible al abrir la sala");
                                    return Ok(());
                                }
                                Err(_) => {
                                    clear_exception(env);
                                    log_jni(env, "Error al consultar BluetoothAdapter al abrir sala");
                                    thread::sleep(RETRY_DELAY);
                                    continue;
                                }
                            };
                            let listener = match env.call_method(
                                &a,
                                jni_str!("listenUsingRfcommWithServiceRecord"),
                                jni_sig!(
                                    "(Ljava/lang/String;Ljava/util/UUID;)Landroid/bluetooth/BluetoothServerSocket;"
                                ),
                                &[JValue::Object(&label), JValue::Object(&uuid)],
                            ) {
                                Ok(value) => match value.l() {
                                    Ok(listener) if !listener.is_null() => listener,
                                    Ok(_) => {
                                        log_jni(
                                            env,
                                            &format!(
                                                "Canal RFCOMM nulo P{} (intento {})",
                                                slot + 1,
                                                attempt + 1
                                            ),
                                        );
                                        thread::sleep(RETRY_DELAY);
                                        continue;
                                    }
                                    Err(_) => {
                                        clear_exception(env);
                                        log_jni(
                                            env,
                                            &format!(
                                                "No se pudo abrir el canal P{} (intento {})",
                                                slot + 1,
                                                attempt + 1
                                            ),
                                        );
                                        thread::sleep(RETRY_DELAY);
                                        continue;
                                    }
                                },
                                Err(_) => {
                                    clear_exception(env);
                                    log_jni(
                                        env,
                                        &format!(
                                            "No se pudo abrir el canal P{} (intento {})",
                                            slot + 1,
                                            attempt + 1
                                        ),
                                    );
                                    thread::sleep(RETRY_DELAY);
                                    continue;
                                }
                            };
                            if !register(env, &handles, &listener)? {
                                return Ok(());
                            }
                            match env.call_method(
                                &listener,
                                jni_str!("accept"),
                                jni_sig!("()Landroid/bluetooth/BluetoothSocket;"),
                                &[],
                            ) {
                                Ok(value) => {
                                    let sock = match value.l() {
                                        Ok(sock) if !sock.is_null() => sock,
                                        Ok(_) => {
                                            close_object(env, &listener);
                                            thread::sleep(RETRY_DELAY);
                                            continue;
                                        }
                                        Err(_) => {
                                            clear_exception(env);
                                            close_object(env, &listener);
                                            thread::sleep(RETRY_DELAY);
                                            continue;
                                        }
                                    };
                                    close_object(env, &listener);
                                    if !register(env, &handles, &sock)? {
                                        return Ok(());
                                    }
                                    accepted = Some(sock);
                                    break;
                                }
                                Err(_) => {
                                    let was_cancelled = cancelled(&handles);
                                    clear_exception(env);
                                    close_object(env, &listener);
                                    if was_cancelled || cancelled(&handles) {
                                        return Ok(());
                                    }
                                    log_jni(
                                        env,
                                        &format!(
                                            "Aceptación RFCOMM P{} fallida (intento {}/{})",
                                            slot + 1,
                                            attempt + 1,
                                            LISTEN_ATTEMPTS
                                        ),
                                    );
                                    thread::sleep(RETRY_DELAY);
                                }
                            }
                        }
                        match accepted {
                            Some(sock) => sock,
                            None => {
                                log_jni(
                                    env,
                                    &format!("Se agotaron los reintentos del canal P{}", slot + 1),
                                );
                                return Ok(());
                            }
                        }
                    };
                    let os = match env.call_method(
                        &socket,
                        jni_str!("getOutputStream"),
                        jni_sig!("()Ljava/io/OutputStream;"),
                        &[],
                    ) {
                        Ok(value) => match value.l() {
                            Ok(os) if !os.is_null() => os,
                            _ => {
                                clear_exception(env);
                                log_jni(env, "El socket RFCOMM no tiene salida");
                                return Ok(());
                            }
                        },
                        Err(_) => {
                            clear_exception(env);
                            log_jni(env, "El socket RFCOMM no tiene salida");
                            return Ok(());
                        }
                    };
                    let os = env.new_global_ref(os)?;
                    let input = match env.call_method(
                        &socket,
                        jni_str!("getInputStream"),
                        jni_sig!("()Ljava/io/InputStream;"),
                        &[],
                    ) {
                        Ok(value) => match value.l() {
                            Ok(input) if !input.is_null() => input,
                            _ => {
                                clear_exception(env);
                                log_jni(env, "El socket RFCOMM no tiene entrada");
                                return Ok(());
                            }
                        },
                        Err(_) => {
                            clear_exception(env);
                            log_jni(env, "El socket RFCOMM no tiene entrada");
                            return Ok(());
                        }
                    };
                    let stream = env.new_object(
                        jni_str!("java/io/DataInputStream"),
                        jni_sig!("(Ljava/io/InputStream;)V"),
                        &[JValue::Object(&input)],
                    )?;
                    let output_vm = thread_vm.clone();
                    let other = handles.clone();
                    thread::spawn(move || {
                        let _ = output_vm.attach_current_thread(|env| -> Result<()> {
                            let bytes = env.new_byte_array(40)?;
                            for frame in rx {
                                let signed = frame.map(|n| n as i8);
                                if bytes.set_region(env, 0, &signed).is_err() {
                                    clear_exception(env);
                                    break;
                                }
                                if env
                                    .call_method(
                                        &os,
                                        jni_str!("write"),
                                        jni_sig!("([B)V"),
                                        &[JValue::Object(&bytes)],
                                    )
                                    .is_err()
                                {
                                    clear_exception(env);
                                    log_jni(env, "Escritura RFCOMM interrumpida");
                                    break;
                                }
                            }
                            Ok(())
                        });
                        close(&output_vm, &other);
                    });
                    let bytes = env.new_byte_array(40)?;
                    let mut buf = [0i8; 40];
                    loop {
                        if env
                            .call_method(
                                &stream,
                                jni_str!("readFully"),
                                jni_sig!("([B)V"),
                                &[JValue::Object(&bytes)],
                            )
                            .is_err()
                        {
                            clear_exception(env);
                            break;
                        }
                        if bytes.get_region(env, 0, &mut buf).is_err() {
                            clear_exception(env);
                            break;
                        }
                        if tx.send(buf.map(|b| b as u8)).is_err() {
                            break;
                        }
                    }
                    Ok(())
                });
                if let Err(error) = outcome {
                    let message = format!("Hilo RFCOMM P{} terminó con error: {error:?}", slot + 1);
                    let _ = thread_vm.attach_current_thread(|env| -> Result<()> {
                        log_jni(env, &message);
                        Ok(())
                    });
                }
                close(&thread_vm, &handles);
            });
        if spawned.is_err() {
            let _ = threads_close(&vm, &sockets);
            return None;
        }
        Some(Link {
            transport: Some((vm, sockets)),
            out,
            incoming,
        })
    }
}

fn device_label(env: &mut Env, dev: &JObject) -> String {
    let name = match env.call_method(
        dev,
        jni_str!("getName"),
        jni_sig!("()Ljava/lang/String;"),
        &[],
    ) {
        Ok(value) => match value.l() {
            Ok(name) if !name.is_null() => name,
            Ok(_) => return "DISPOSITIVO".into(),
            Err(_) => {
                clear_exception(env);
                return "DISPOSITIVO".into();
            }
        },
        Err(_) => {
            clear_exception(env);
            return "DISPOSITIVO".into();
        }
    };
    let label = match env.cast_local::<JString>(name) {
        Ok(value) => match value.try_to_string(env) {
            Ok(text) => text,
            Err(_) => {
                clear_exception(env);
                "DISPOSITIVO".into()
            }
        },
        Err(_) => {
            clear_exception(env);
            "DISPOSITIVO".into()
        }
    };
    label.chars().take(24).collect()
}

fn has_permission(env: &mut Env, activity: &Object, permission: &str) -> Result<bool> {
    let perm = env.new_string(permission)?;
    let state = call!(
        env,
        activity,
        "checkSelfPermission",
        "(Ljava/lang/String;)I",
        JValue::Object(&perm)
    )
    .i()?;
    Ok(state == 0)
}

fn clear_exception(env: &Env) {
    if env.exception_check() {
        env.exception_clear();
    }
}

fn log_jni(env: &mut Env, message: &str) {
    clear_exception(env);
    let _ = (|| -> Result<()> {
        let tag = env.new_string("AIRebellionBT")?;
        let text = env.new_string(message)?;
        env.call_static_method(
            jni_str!("android/util/Log"),
            jni_str!("e"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)I"),
            &[JValue::Object(&tag), JValue::Object(&text)],
        )?;
        Ok(())
    })();
    clear_exception(env);
}

fn adapter<'a>(env: &mut Env<'a>, activity: &Object) -> Result<JObject<'a>> {
    let service = env.new_string("bluetooth")?;
    let manager = call!(
        env,
        activity,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        JValue::Object(&service)
    )
    .l()?;
    if manager.is_null() {
        return Ok(manager);
    }
    call!(
        env,
        &manager,
        "getAdapter",
        "()Landroid/bluetooth/BluetoothAdapter;"
    )
    .l()
}

fn cancel_discovery(env: &mut Env, activity: &Object) {
    match adapter(env, activity) {
        Ok(a) if !a.is_null() => {
            if env
                .call_method(&a, jni_str!("cancelDiscovery"), jni_sig!("()Z"), &[])
                .is_err()
            {
                clear_exception(env);
            }
        }
        _ => clear_exception(env),
    }
}

fn cancelled(handles: &Sockets) -> bool {
    handles.lock().map(|slot| slot.is_none()).unwrap_or(true)
}

fn close_object(env: &mut Env, obj: &JObject) {
    if env
        .call_method(obj, jni_str!("close"), jni_sig!("()V"), &[])
        .is_err()
    {
        clear_exception(env);
    }
}

fn register(env: &mut Env, sockets: &Sockets, obj: &JObject) -> Result<bool> {
    let global = env.new_global_ref(obj)?;
    let mut guard = sockets.lock().unwrap();
    if let Some(list) = guard.as_mut() {
        list.push(global);
        Ok(true)
    } else {
        drop(guard);
        let _ = env.call_method(&global, jni_str!("close"), jni_sig!("()V"), &[]);
        clear_exception(env);
        Ok(false)
    }
}

fn threads_close(vm: &JavaVM, sockets: &Sockets) {
    let handles = sockets.lock().unwrap().take();
    if let Some(list) = handles {
        let list = Arc::new(list);
        let vm_clone = vm.clone();
        let _ = thread::Builder::new()
            .name("RFCOMM close".into())
            .spawn(move || {
                let _ = vm_clone.attach_current_thread(|env| -> Result<()> {
                    for s in list.iter() {
                        close_object(env, s);
                    }
                    Ok(())
                });
            });
    }
}

fn close(vm: &JavaVM, sockets: &Sockets) {
    let handles = sockets.lock().unwrap().take();
    if let Some(list) = handles {
        let _ = vm.attach_current_thread(|env| -> Result<()> {
            for s in &list {
                close_object(env, s);
            }
            Ok(())
        });
    }
}

pub struct Link {
    transport: Option<(JavaVM, Sockets)>,
    out: SyncSender<Frame>,
    incoming: Receiver<Frame>,
}
impl Link {
    #[cfg(test)]
    pub(crate) fn pair() -> (Self, Self) {
        let (a_out, b_in) = mpsc::sync_channel(60);
        let (b_out, a_in) = mpsc::sync_channel(60);
        (
            Self {
                transport: None,
                out: a_out,
                incoming: a_in,
            },
            Self {
                transport: None,
                out: b_out,
                incoming: b_in,
            },
        )
    }

    pub fn send(&self, f: Frame) -> bool {
        self.out.try_send(f).is_ok()
    }
    pub fn recv(&self) -> std::result::Result<Frame, TryRecvError> {
        self.incoming.try_recv()
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        if let Some((vm, sockets)) = self.transport.take() {
            threads_close(&vm, &sockets);
        }
    }
}
