//! Transporte Android clásico. Un canal RFCOMM seguro por plaza, solo dispositivos
//! vinculados. Los sockets y las llamadas JNI bloqueantes viven fuera del juego.
use crate::native_activity::ANativeActivity;
use jni::{
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JString},
    refs::Global,
    Env, JValue, JavaVM,
};
use std::ffi::c_void;
use std::{
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        mpsc::{self, Receiver, SyncSender, TryRecvError},
        Arc, Mutex,
    },
    thread,
};

pub type Frame = [u8; 40];
type Object = Global<JObject<'static>>;
type Sockets = Arc<Mutex<Option<Vec<Object>>>>;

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

// El Looper de la actividad es el único que muestra el diálogo de Android.
pub struct Permission {
    reader: UnixStream,
    vm: JavaVM,
    activity: Arc<Object>,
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
    let _ = state.vm.attach_current_thread(|env| -> Result<()> {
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
        let permission = env.new_string("android.permission.BLUETOOTH_CONNECT")?;
        let names = env.new_object_array(1, jni_str!("java/lang/String"), &permission)?;
        call!(
            env,
            &*state.activity,
            "requestPermissions",
            "([Ljava/lang/String;I)V",
            JValue::Object(&names),
            JValue::Int(94)
        );
        Ok(())
    });
    1
}

pub struct Radio {
    vm: JavaVM,
    activity: Arc<Object>,
    writer: UnixStream,
    api: i32,
    paired: Vec<(String, Object)>,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Connect,
    Enable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unsupported,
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
    fn open(&self, slot: usize, host: bool) -> Option<Link>;
}

impl Radio {
    /// El callback y el destructor de Permission se ejecutan en el mismo hilo principal.
    pub unsafe fn init(a: *mut ANativeActivity) -> Option<(Self, Box<Permission>)> {
        let looper = ALooper_forThread();
        if looper.is_null() {
            return None;
        }
        let vm = JavaVM::from_raw((*a).vm.cast());
        let activity = Arc::new(
            vm.attach_current_thread(|env| -> Result<Object> {
                env.new_global_ref(JObject::from_raw(env, (*a).clazz.cast()))
            })
            .ok()?,
        );
        let (reader, writer) = UnixStream::pair().ok()?;
        let mut state = Box::new(Permission {
            reader,
            vm: vm.clone(),
            activity: activity.clone(),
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
                writer,
                api: (*a).sdk_version,
                paired: vec![],
                index: 0,
            },
            state,
        ))
    }
}

impl LobbyRadio for Radio {
    fn prompt(&mut self, dialog: Dialog) -> bool {
        self.writer.write_all(&[dialog as u8]).is_ok()
    }

    fn refresh(&mut self) -> Result<Status> {
        let previous = std::mem::take(&mut self.paired);
        let selected = previous.get(self.index);
        self.index = 0;
        self.vm.attach_current_thread(|env| -> Result<Status> {
            let a = adapter(env, &self.activity)?;
            if a.is_null() {
                return Ok(Status::Unsupported);
            }
            if self.api >= 31 {
                let perm = env.new_string("android.permission.BLUETOOTH_CONNECT")?;
                if call!(
                    env,
                    &*self.activity,
                    "checkSelfPermission",
                    "(Ljava/lang/String;)I",
                    JValue::Object(&perm)
                )
                .i()?
                    != 0
                {
                    return Ok(Status::Permission);
                }
            }
            match call!(env, &a, "getState", "()I").i()? {
                11 => return Ok(Status::Starting), // STATE_TURNING_ON
                12 => {}                           // STATE_ON
                _ => return Ok(Status::Off),
            }
            let set = call!(env, &a, "getBondedDevices", "()Ljava/util/Set;").l()?;
            let iter = call!(env, &set, "iterator", "()Ljava/util/Iterator;").l()?;
            while call!(env, &iter, "hasNext", "()Z").z()? {
                env.with_local_frame(16, |env| -> Result<()> {
                    let dev = call!(env, &iter, "next", "()Ljava/lang/Object;").l()?;
                    // El orden del Set puede cambiar al volver del diálogo.
                    if let Some((_, old)) = selected {
                        if call!(
                            env,
                            &dev,
                            "equals",
                            "(Ljava/lang/Object;)Z",
                            JValue::Object(old)
                        )
                        .z()?
                        {
                            self.index = self.paired.len();
                        }
                    }
                    let name = call!(env, &dev, "getName", "()Ljava/lang/String;").l()?;
                    let label = if name.is_null() {
                        "DISPOSITIVO".into()
                    } else {
                        env.cast_local::<JString>(name)?.try_to_string(env)?
                    };
                    self.paired
                        .push((label.chars().take(24).collect(), env.new_global_ref(dev)?));
                    Ok(())
                })?;
            }
            Ok(Status::Ready)
        })
    }
    fn next(&mut self) {
        self.index = (self.index + 1) % self.paired.len().max(1);
    }
    fn device(&self) -> Option<&str> {
        self.paired.get(self.index).map(|p| p.0.as_str())
    }
    fn open(&self, slot: usize, host: bool) -> Option<Link> {
        let peer = if host {
            None
        } else {
            let dev = &self.paired.get(self.index)?.1;
            Some(
                self.vm
                    .attach_current_thread(|env| -> Result<Object> { env.new_global_ref(dev) })
                    .ok()?,
            )
        };
        let vm = self.vm.clone();
        let sockets = Arc::new(Mutex::new(Some(vec![])));
        let handles = Arc::clone(&sockets);
        let (out, rx) = mpsc::sync_channel::<Frame>(60);
        let (tx, incoming) = mpsc::sync_channel::<Frame>(120);
        let thread_vm = vm.clone();
        let activity = self.activity.clone();
        thread::spawn(move || {
            let _=thread_vm.attach_current_thread(|env|->Result<()>{
                let text=env.new_string(format!("876f5ff0-f65e-409c-a6f7-a6a093fedb0{}",slot))?;
                let uuid=env.call_static_method(jni_str!("java/util/UUID"),jni_str!("fromString"),
                    jni_sig!("(Ljava/lang/String;)Ljava/util/UUID;"),&[JValue::Object(&text)])?.l()?;
                let socket=if let Some(dev)=peer {
                    let sock=call!(env,dev,"createRfcommSocketToServiceRecord","(Ljava/util/UUID;)Landroid/bluetooth/BluetoothSocket;",JValue::Object(&uuid)).l()?;
                    if !register(env,&handles,&sock)? {return Ok(());}
                    call!(env,&sock,"connect","()V");
                    sock
                } else {
                    let a=adapter(env, &activity)?;
                    let label=env.new_string(format!("IA Rebellion P{}",slot+1))?;
                    let listener=call!(env,a,"listenUsingRfcommWithServiceRecord","(Ljava/lang/String;Ljava/util/UUID;)Landroid/bluetooth/BluetoothServerSocket;",JValue::Object(&label),JValue::Object(&uuid)).l()?;
                    if !register(env,&handles,&listener)? {return Ok(());}
                    let sock=call!(env,&listener,"accept","()Landroid/bluetooth/BluetoothSocket;").l()?;
                    call!(env,&listener,"close","()V");
                    if !register(env,&handles,&sock)? {return Ok(());}
                    sock
                };
                let os=call!(env,&socket,"getOutputStream","()Ljava/io/OutputStream;").l()?;
                let os=env.new_global_ref(os)?;
                let input=call!(env,&socket,"getInputStream","()Ljava/io/InputStream;").l()?;
                let stream=env.new_object(jni_str!("java/io/DataInputStream"),jni_sig!("(Ljava/io/InputStream;)V"),&[JValue::Object(&input)])?;
                let output_vm=thread_vm.clone();
                let other=handles.clone();
                thread::spawn(move || {
                    let _=output_vm.attach_current_thread(|env|->Result<()>{
                        let bytes=env.new_byte_array(40)?;
                        for frame in rx {
                            bytes.set_region(env,0,&frame.map(|n|n as i8))?;
                            call!(env,&os,"write","([B)V",JValue::Object(&bytes));
                        }
                        Ok(())
                    });
                    close(&output_vm,&other);
                });
                let bytes=env.new_byte_array(40)?;
                let mut buf=[0i8;40];
                loop {
                    call!(env,&stream,"readFully","([B)V",JValue::Object(&bytes));
                    bytes.get_region(env,0,&mut buf)?;
                    if tx.send(buf.map(|b|b as u8)).is_err() {break;}
                }
                Ok(())
            });
            close(&thread_vm, &handles);
        });
        Some(Link {
            transport: Some((vm, sockets)),
            out,
            incoming,
        })
    }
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
fn register(env: &mut Env, sockets: &Sockets, obj: &JObject) -> Result<bool> {
    if let Some(list) = sockets.lock().unwrap().as_mut() {
        list.push(env.new_global_ref(obj)?);
        Ok(true)
    } else {
        call!(env, obj, "close", "()V");
        Ok(false)
    }
}
fn close(vm: &JavaVM, sockets: &Sockets) {
    let handles = sockets.lock().unwrap().take();
    if let Some(list) = handles {
        let _ = vm.attach_current_thread(|env| -> Result<()> {
            for s in list {
                if env
                    .call_method(s, jni_str!("close"), jni_sig!("()V"), &[])
                    .is_err()
                {
                    env.exception_clear();
                }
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
            thread::spawn(move || close(&vm, &sockets));
        }
    }
}
