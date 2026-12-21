use super::{Home, Pin, TOOLS};
use jni::{
    JNIEnv, JavaVM,
    objects::{JBooleanArray, JByteArray, JObject, JObjectArray, JString, WeakRef},
};
use rune::{AppHandle, Pixels};
use std::cell::RefCell;

// RuneView creates the app and dispatches remote events on the Android UI thread.
thread_local! {
    static APP: RefCell<Option<AppHandle<Home>>> = const { RefCell::new(None) };
    static HOST: RefCell<Option<(JavaVM, WeakRef)>> = const { RefCell::new(None) };
}

pub fn connect(app: AppHandle<Home>) {
    APP.replace(Some(app));
}

fn with_host(call: impl FnOnce(&mut JNIEnv, JObject) -> jni::errors::Result<()>) {
    HOST.with_borrow(|host| {
        let Some((vm, activity)) = host else { return };
        let Ok(mut env) = vm.get_env() else { return };
        if let Ok(Some(activity)) = activity.upgrade_local(&env)
            && let Err(e) = call(&mut env, activity)
        {
            eprintln!("Home action failed: {e}");
            let _ = env.exception_clear();
        }
    });
}

pub fn launch(index: usize) {
    with_host(|env, activity| {
        env.call_method(activity, "launch", "(I)V", &[(index as i32).into()])?;
        Ok(())
    });
}

fn send(method: &str, value: &str) {
    with_host(|env, activity| {
        let arg = env.new_string(value)?;
        env.call_method(activity, method, "(Ljava/lang/String;)V", &[(&arg).into()])?;
        Ok(())
    });
}

pub fn save(pins: &[Pin]) {
    let order = pins.iter().map(|pin| pin.pkg.as_str()).collect::<Vec<_>>();
    send("savePins", &order.join(","));
}

pub fn app_info(pkg: &str) {
    send("appInfo", pkg);
}

pub fn uninstall(pkg: &str) {
    send("uninstallPin", pkg);
}

#[unsafe(no_mangle)]
extern "system" fn Java_bot_nako_launcher_HomeActivity_setClock(
    mut env: JNIEnv,
    _: JObject,
    date: JString,
    time: JString,
) {
    let Ok(date) = env.get_string(&date).map(String::from) else {
        return;
    };
    let Ok(time) = env.get_string(&time).map(String::from) else {
        return;
    };
    APP.with_borrow(|app| {
        if let Some(app) = app {
            app.update(move |home, _| {
                home.date = date;
                home.time = time;
            });
        }
    });
}

#[unsafe(no_mangle)]
extern "system" fn Java_bot_nako_launcher_HomeActivity_setImage(
    env: JNIEnv,
    host: JObject,
    slot: i32,
    width: i32,
    height: i32,
    data: JByteArray,
) {
    if slot == -1
        && let (Ok(vm), Ok(Some(activity))) = (env.get_java_vm(), env.new_weak_ref(host))
    {
        HOST.replace(Some((vm, activity)));
    }
    let Ok(bytes) = env.convert_byte_array(data) else {
        return;
    };
    if width <= 0 || height <= 0 || bytes.len() as i64 != width as i64 * height as i64 * 4 {
        return;
    }
    APP.with_borrow(|app| {
        if let Some(app) = app {
            app.update(move |home, _| {
                let pixels = Pixels::from_rgba(width as u32, height as u32, bytes);
                if slot == -1 {
                    home.wallpaper = Some(pixels);
                } else if let Some(pin) = home.pins.get_mut(slot as usize) {
                    pin.banner = Some(pixels);
                }
            });
        }
    });
}

#[unsafe(no_mangle)]
extern "system" fn Java_bot_nako_launcher_HomeActivity_setPins(
    mut env: JNIEnv,
    _: JObject,
    labels: JObjectArray,
    packages: JObjectArray,
    removable: JBooleanArray,
) {
    let Ok(count) = env.get_array_length(&labels) else {
        return;
    };
    let mut flags = vec![0; count as usize];
    if env
        .get_boolean_array_region(&removable, 0, &mut flags)
        .is_err()
    {
        return;
    }
    let mut pins = Vec::new();
    for (i, flag) in flags.into_iter().enumerate() {
        let mut string = |values: &JObjectArray| -> jni::errors::Result<String> {
            let value = env.get_object_array_element(values, i as i32)?;
            let value = env.auto_local(JString::from(value));
            Ok(env.get_string(&value)?.into())
        };
        let (Ok(label), Ok(pkg)) = (string(&labels), string(&packages)) else {
            return;
        };
        pins.push(Pin {
            label,
            pkg,
            removable: flag != 0,
            banner: None,
        });
    }
    APP.with_borrow(|app| {
        if let Some(app) = app {
            app.update(move |home, tx| {
                let initial = home.pins.is_empty();
                home.pressed = None;
                home.edit = None;
                home.pins = pins;
                if initial || home.selected >= TOOLS.len() + home.pins.len() {
                    home.selected = if home.pins.is_empty() { 2 } else { TOOLS.len() };
                }
                tx.focus(home.tile_key(home.selected), true);
            });
        }
    });
}
