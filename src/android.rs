use super::{Home, Pin, TOOLS};
use jni::{
    JNIEnv, JavaVM,
    objects::{JByteArray, JObject, JObjectArray, JString, WeakRef},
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

pub fn launch(index: usize) {
    HOST.with_borrow(|host| {
        let Some((vm, activity)) = host else { return };
        let Ok(mut env) = vm.get_env() else { return };
        if let Ok(Some(activity)) = activity.upgrade_local(&env)
            && let Err(e) = env.call_method(activity, "launch", "(I)V", &[(index as i32).into()])
        {
            eprintln!("Could not launch tile: {e}");
            let _ = env.exception_clear();
        }
    });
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
) {
    let Ok(count) = env.get_array_length(&labels) else {
        return;
    };
    let mut pins = Vec::new();
    for i in 0..count {
        let Ok(label) = env.get_object_array_element(&labels, i) else {
            return;
        };
        let label = env.auto_local(JString::from(label));
        let Ok(label) = env.get_string(&label) else {
            return;
        };
        pins.push(Pin {
            label: label.into(),
            banner: None,
        });
    }
    APP.with_borrow(|app| {
        if let Some(app) = app {
            app.update(move |home, tx| {
                let initial = home.pins.is_empty();
                home.pins = pins;
                if initial || home.selected >= TOOLS.len() + home.pins.len() {
                    home.selected = if home.pins.is_empty() { 2 } else { TOOLS.len() };
                    tx.focus(format!("tile{}", home.selected), true);
                }
            });
        }
    });
}
