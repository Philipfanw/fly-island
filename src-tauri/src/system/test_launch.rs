//! Local test deliveries must not silently hand off to a different installed build.
use std::path::Path;
fn is_test_location(exe:&Path)->bool{
    exe.parent().and_then(Path::file_name).and_then(|name|name.to_str()).is_some_and(|name|name.eq_ignore_ascii_case("FlyIsland-latest-test")||name.starts_with("runtime-prepared-"))
}
pub(crate) fn allow()->bool{
    let Ok(exe)=std::env::current_exe()else{return true;};
    if !is_test_location(&exe){return true;}
    let Some(other)=crate::win32::process::find_running_executable(&["fly-island.exe"],|pid|pid!=std::process::id())else{return true;};
    if crate::win32::process::same_path(&exe,Path::new(&other)){return true;}
    crate::win32::message_box::show_warning("Fly Island 测试版未启动 / Test build not started",&format!("当前运行的是另一份 Fly Island：\n{other}\n\n请从托盘退出它，再启动本测试版：\n{}\n\nAnother build is running. Exit it from the tray, then reopen this test build.",exe.display()));
    false
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn only_local_test_delivery_locations_use_the_preflight(){
        assert!(is_test_location(Path::new("C:/work/outputs/FlyIsland-latest-test/fly-island.exe")));
        assert!(is_test_location(Path::new("C:/work/runtime-prepared-owned/fly-island.exe")));
        assert!(!is_test_location(Path::new("C:/Users/owner/AppData/Local/fly-island/fly-island.exe")));
    }
}
