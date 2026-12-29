#[cfg(feature = "cuda-11040")]
mod sys_11040;
#[cfg(feature = "cuda-11040")]
pub use sys_11040::*;

#[cfg(feature = "cuda-11050")]
mod sys_11050;
#[cfg(feature = "cuda-11050")]
pub use sys_11050::*;

#[cfg(feature = "cuda-11060")]
mod sys_11060;
#[cfg(feature = "cuda-11060")]
pub use sys_11060::*;

#[cfg(feature = "cuda-11070")]
mod sys_11070;
#[cfg(feature = "cuda-11070")]
pub use sys_11070::*;

#[cfg(feature = "cuda-11080")]
mod sys_11080;
#[cfg(feature = "cuda-11080")]
pub use sys_11080::*;

#[cfg(feature = "cuda-12000")]
mod sys_12000;
#[cfg(feature = "cuda-12000")]
pub use sys_12000::*;

#[cfg(feature = "cuda-12010")]
mod sys_12010;
#[cfg(feature = "cuda-12010")]
pub use sys_12010::*;

#[cfg(feature = "cuda-12020")]
mod sys_12020;
#[cfg(feature = "cuda-12020")]
pub use sys_12020::*;

#[cfg(feature = "cuda-12030")]
mod sys_12030;
#[cfg(feature = "cuda-12030")]
pub use sys_12030::*;

#[cfg(feature = "cuda-12040")]
mod sys_12040;
#[cfg(feature = "cuda-12040")]
pub use sys_12040::*;

#[cfg(feature = "cuda-12050")]
mod sys_12050;
#[cfg(feature = "cuda-12050")]
pub use sys_12050::*;

#[cfg(feature = "cuda-12060")]
mod sys_12060;
#[cfg(feature = "cuda-12060")]
pub use sys_12060::*;

#[cfg(feature = "cuda-12080")]
mod sys_12080;
#[cfg(feature = "cuda-12080")]
pub use sys_12080::*;

#[cfg(feature = "cuda-12090")]
mod sys_12090;
#[cfg(feature = "cuda-12090")]
pub use sys_12090::*;

#[cfg(feature = "cuda-13000")]
mod sys_13000;
#[cfg(feature = "cuda-13000")]
pub use sys_13000::*;

#[cfg(feature = "cuda-13010")]
mod sys_13010;
#[cfg(feature = "cuda-13010")]
pub use sys_13010::*;

#[cfg(feature = "cuda-13020")]
mod sys_13020;
#[cfg(feature = "cuda-13020")]
pub use sys_13020::*;

#[cfg(feature = "cuda-13030")]
mod sys_13030;
#[cfg(feature = "cuda-13030")]
pub use sys_13030::*;

/// Check if the driver library is available on the system.
pub fn is_available() -> bool {
    driver_candidates()
        .iter()
        .any(|x| unsafe { Lib::new(x).is_ok() })
}

fn driver_candidates() -> std::vec::Vec<std::string::String> {
    let mut choices = crate::get_lib_name_candidates("cuda");
    choices.extend(crate::get_lib_name_candidates("nvcuda"));
    // WSL projects the Windows host driver here. A Linux compatibility
    // library earlier on LD_LIBRARY_PATH can load successfully but see no GPUs.
    #[cfg(all(target_os = "linux", feature = "std"))]
    {
        const WSL_DRIVER: &str = "/usr/lib/wsl/lib/libcuda.so.1";
        if std::path::Path::new(WSL_DRIVER).is_file() {
            choices.insert(0, WSL_DRIVER.into());
        }
    }
    choices
}

pub unsafe fn lib() -> &'static Lib {
    static LIB: std::sync::OnceLock<Lib> = std::sync::OnceLock::new();
    LIB.get_or_init(|| {
        let lib_name = "cuda";

        let choices = driver_candidates();

        for choice in choices.iter() {
            if let Ok(lib) = Lib::new(choice) {
                return lib;
            }
        }
        crate::panic_no_lib_found(lib_name, &choices);
    })
}
