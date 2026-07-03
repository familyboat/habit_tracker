use crate::models::AppData;
use std::fs;
use std::path::PathBuf;

const FILE_NAME: &str = "habit_tracker_data.json";

/// 获取应用私有数据目录。
/// - Android: 通过 JNI 调用 Context.getFilesDir()，得到 app 私有、卸载即清除的目录。
/// - 桌面 (Linux/macOS/Windows): 使用系统标准数据目录下的 habit_tracker 子目录。
fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(dir) = android_files_dir() {
            return dir;
        }
        // 回退：理论上不应该走到这里
        PathBuf::from("/data/data/habit_tracker/files")
    }

    #[cfg(not(target_os = "android"))]
    {
        let base = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
        let dir = base.join("habit_tracker");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    use jni::objects::{JObject, JString};
    use jni::JavaVM;

    let ctx = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(ctx.context().cast()) };

    let files_dir = env
        .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
        .ok()?
        .l()
        .ok()?;
    let path_jstring: JString = env
        .call_method(&files_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .ok()?
        .l()
        .ok()?
        .into();
    let path_str: String = env.get_string(&path_jstring).ok()?.into();
    Some(PathBuf::from(path_str))
}

fn data_path() -> PathBuf {
    data_dir().join(FILE_NAME)
}

pub fn load() -> AppData {
    let path = data_path();
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppData::default(),
    }
}

pub fn save(data: &AppData) {
    let path = data_path();
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}
