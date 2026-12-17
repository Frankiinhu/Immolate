//! Dynamic OpenCL host interface matching `immolate.c` and `lib/immolate.h`.
//!
//! Dynamically loads the system OpenCL runtime (`OpenCL.dll` on Windows,
//! `libOpenCL.so` on Linux, `OpenCL.framework` on macOS) with zero external
//! crate dependencies.

use std::ffi::{c_char, c_void, CStr, CString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::{Duration, Instant};

use crate::error::{ImmolateError, Result};
use crate::instance::GameVersion;
use crate::seed::Seed;

const DEFAULT_SEARCH_CL: &str = include_str!("../search.cl");

// ============================================================================
// OpenCL C ABI types and constants
// ============================================================================

type ClInt = i32;
type ClUint = u32;
type ClLong = i64;
type ClUlong = u64;
type ClBool = u32;
type ClBitfield = u64;
type ClDeviceType = ClBitfield;
type ClMemFlags = ClBitfield;
type ClCommandQueueProperties = ClBitfield;
type ClPlatformInfo = u32;
type ClDeviceInfo = u32;
type ClProgramBuildInfo = u32;
type ClContextProperties = isize;

type ClPlatformId = *mut c_void;
type ClDeviceId = *mut c_void;
type ClContext = *mut c_void;
type ClCommandQueue = *mut c_void;
type ClMem = *mut c_void;
type ClProgram = *mut c_void;
type ClKernel = *mut c_void;
type ClEvent = *mut c_void;

const CL_SUCCESS: ClInt = 0;
const CL_BUILD_PROGRAM_FAILURE: ClInt = -11;
const CL_TRUE: ClBool = 1;

const CL_PLATFORM_VERSION: ClPlatformInfo = 0x0901;
const CL_PLATFORM_NAME: ClPlatformInfo = 0x0902;
const CL_PLATFORM_VENDOR: ClPlatformInfo = 0x0903;

const CL_DEVICE_TYPE_CPU: ClDeviceType = 1 << 1;
const CL_DEVICE_TYPE_GPU: ClDeviceType = 1 << 2;
const CL_DEVICE_TYPE_ACCELERATOR: ClDeviceType = 1 << 3;
const CL_DEVICE_TYPE_ALL: ClDeviceType = 0xFFFF_FFFF;

const CL_DEVICE_TYPE: ClDeviceInfo = 0x1000;
const CL_DEVICE_MAX_COMPUTE_UNITS: ClDeviceInfo = 0x1002;
const CL_DEVICE_MAX_CLOCK_FREQUENCY: ClDeviceInfo = 0x100C;
const CL_DEVICE_NAME: ClDeviceInfo = 0x102B;
const CL_DEVICE_VENDOR: ClDeviceInfo = 0x102C;
const CL_DEVICE_VERSION: ClDeviceInfo = 0x102F;
const CL_DEVICE_DOUBLE_FP_CONFIG: ClDeviceInfo = 0x1032;

const CL_MEM_READ_WRITE: ClMemFlags = 1 << 0;
const CL_PROGRAM_BUILD_LOG: ClProgramBuildInfo = 0x1183;

type FnClGetPlatformIDs = unsafe extern "system" fn(ClUint, *mut ClPlatformId, *mut ClUint) -> ClInt;
type FnClGetPlatformInfo =
    unsafe extern "system" fn(ClPlatformId, ClPlatformInfo, usize, *mut c_void, *mut usize) -> ClInt;
type FnClGetDeviceIDs =
    unsafe extern "system" fn(ClPlatformId, ClDeviceType, ClUint, *mut ClDeviceId, *mut ClUint) -> ClInt;
type FnClGetDeviceInfo =
    unsafe extern "system" fn(ClDeviceId, ClDeviceInfo, usize, *mut c_void, *mut usize) -> ClInt;
type FnClCreateContext = unsafe extern "system" fn(
    *const ClContextProperties,
    ClUint,
    *const ClDeviceId,
    *const c_void,
    *mut c_void,
    *mut ClInt,
) -> ClContext;
type FnClReleaseContext = unsafe extern "system" fn(ClContext) -> ClInt;
type FnClCreateCommandQueue =
    unsafe extern "system" fn(ClContext, ClDeviceId, ClCommandQueueProperties, *mut ClInt) -> ClCommandQueue;
type FnClReleaseCommandQueue = unsafe extern "system" fn(ClCommandQueue) -> ClInt;
type FnClCreateProgramWithSource = unsafe extern "system" fn(
    ClContext,
    ClUint,
    *const *const c_char,
    *const usize,
    *mut ClInt,
) -> ClProgram;
type FnClReleaseProgram = unsafe extern "system" fn(ClProgram) -> ClInt;
type FnClBuildProgram = unsafe extern "system" fn(
    ClProgram,
    ClUint,
    *const ClDeviceId,
    *const c_char,
    *const c_void,
    *mut c_void,
) -> ClInt;
type FnClGetProgramBuildInfo = unsafe extern "system" fn(
    ClProgram,
    ClDeviceId,
    ClProgramBuildInfo,
    usize,
    *mut c_void,
    *mut usize,
) -> ClInt;
type FnClCreateKernel =
    unsafe extern "system" fn(ClProgram, *const c_char, *mut ClInt) -> ClKernel;
type FnClReleaseKernel = unsafe extern "system" fn(ClKernel) -> ClInt;
type FnClSetKernelArg =
    unsafe extern "system" fn(ClKernel, ClUint, usize, *const c_void) -> ClInt;
type FnClCreateBuffer =
    unsafe extern "system" fn(ClContext, ClMemFlags, usize, *mut c_void, *mut ClInt) -> ClMem;
type FnClReleaseMemObject = unsafe extern "system" fn(ClMem) -> ClInt;
type FnClEnqueueWriteBuffer = unsafe extern "system" fn(
    ClCommandQueue,
    ClMem,
    ClBool,
    usize,
    usize,
    *const c_void,
    ClUint,
    *const ClEvent,
    *mut ClEvent,
) -> ClInt;
type FnClEnqueueReadBuffer = unsafe extern "system" fn(
    ClCommandQueue,
    ClMem,
    ClBool,
    usize,
    usize,
    *mut c_void,
    ClUint,
    *const ClEvent,
    *mut ClEvent,
) -> ClInt;
type FnClEnqueueNDRangeKernel = unsafe extern "system" fn(
    ClCommandQueue,
    ClKernel,
    ClUint,
    *const usize,
    *const usize,
    *const usize,
    ClUint,
    *const ClEvent,
    *mut ClEvent,
) -> ClInt;
type FnClFlush = unsafe extern "system" fn(ClCommandQueue) -> ClInt;
type FnClFinish = unsafe extern "system" fn(ClCommandQueue) -> ClInt;

// ============================================================================
// Platform dynamic loader
// ============================================================================

#[cfg(windows)]
mod sys {
    use std::ffi::{c_char, c_void};

    pub type LibHandle = *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const c_char) -> LibHandle;
        fn GetProcAddress(h_module: LibHandle, lp_proc_name: *const c_char) -> *mut c_void;
        fn FreeLibrary(h_lib_module: LibHandle) -> i32;
    }

    pub unsafe fn open_opencl() -> Option<LibHandle> {
        let name = c"OpenCL.dll";
        let handle = LoadLibraryA(name.as_ptr());
        if handle.is_null() {
            None
        } else {
            Some(handle)
        }
    }

    pub unsafe fn get_symbol(handle: LibHandle, name: &std::ffi::CStr) -> *mut c_void {
        GetProcAddress(handle, name.as_ptr())
    }

    pub unsafe fn close_lib(handle: LibHandle) {
        if !handle.is_null() {
            FreeLibrary(handle);
        }
    }
}

#[cfg(not(windows))]
mod sys {
    use std::ffi::{c_char, c_int, c_void};

    pub type LibHandle = *mut c_void;
    const RTLD_NOW: c_int = 2;

    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> LibHandle;
        fn dlsym(handle: LibHandle, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: LibHandle) -> c_int;
    }

    pub unsafe fn open_opencl() -> Option<LibHandle> {
        #[cfg(target_os = "macos")]
        let candidates: &[&std::ffi::CStr] = &[
            c"/System/Library/Frameworks/OpenCL.framework/OpenCL",
            c"libOpenCL.dylib",
        ];
        #[cfg(not(target_os = "macos"))]
        let candidates: &[&std::ffi::CStr] = &[c"libOpenCL.so.1", c"libOpenCL.so"];

        for &cand in candidates {
            let h = dlopen(cand.as_ptr(), RTLD_NOW);
            if !h.is_null() {
                return Some(h);
            }
        }
        None
    }

    pub unsafe fn get_symbol(handle: LibHandle, name: &std::ffi::CStr) -> *mut c_void {
        dlsym(handle, name.as_ptr())
    }

    pub unsafe fn close_lib(handle: LibHandle) {
        if !handle.is_null() {
            dlclose(handle);
        }
    }
}

struct OpenClApi {
    lib: sys::LibHandle,
    get_platform_ids: FnClGetPlatformIDs,
    get_platform_info: FnClGetPlatformInfo,
    get_device_ids: FnClGetDeviceIDs,
    get_device_info: FnClGetDeviceInfo,
    create_context: FnClCreateContext,
    release_context: FnClReleaseContext,
    create_command_queue: FnClCreateCommandQueue,
    release_command_queue: FnClReleaseCommandQueue,
    create_program_with_source: FnClCreateProgramWithSource,
    release_program: FnClReleaseProgram,
    build_program: FnClBuildProgram,
    get_program_build_info: FnClGetProgramBuildInfo,
    create_kernel: FnClCreateKernel,
    release_kernel: FnClReleaseKernel,
    set_kernel_arg: FnClSetKernelArg,
    create_buffer: FnClCreateBuffer,
    release_mem_object: FnClReleaseMemObject,
    enqueue_write_buffer: FnClEnqueueWriteBuffer,
    enqueue_read_buffer: FnClEnqueueReadBuffer,
    enqueue_nd_range_kernel: FnClEnqueueNDRangeKernel,
    flush: FnClFlush,
    finish: FnClFinish,
}

unsafe fn load_sym<T>(lib: sys::LibHandle, name: &CStr) -> Result<T> {
    let ptr = sys::get_symbol(lib, name);
    if ptr.is_null() {
        return Err(ImmolateError::OpenClUnavailable(format!(
            "missing OpenCL symbol {}",
            name.to_string_lossy()
        )));
    }
    Ok(std::mem::transmute_copy(&ptr))
}

impl OpenClApi {
    fn load() -> Result<Self> {
        unsafe {
            let lib = sys::open_opencl().ok_or_else(|| {
                ImmolateError::OpenClUnavailable(
                    "could not load OpenCL runtime library (OpenCL.dll / libOpenCL.so)"
                        .to_string(),
                )
            })?;

            let res = (|| -> Result<Self> {
                Ok(Self {
                    lib,
                    get_platform_ids: load_sym(lib, c"clGetPlatformIDs")?,
                    get_platform_info: load_sym(lib, c"clGetPlatformInfo")?,
                    get_device_ids: load_sym(lib, c"clGetDeviceIDs")?,
                    get_device_info: load_sym(lib, c"clGetDeviceInfo")?,
                    create_context: load_sym(lib, c"clCreateContext")?,
                    release_context: load_sym(lib, c"clReleaseContext")?,
                    create_command_queue: load_sym(lib, c"clCreateCommandQueue")?,
                    release_command_queue: load_sym(lib, c"clReleaseCommandQueue")?,
                    create_program_with_source: load_sym(lib, c"clCreateProgramWithSource")?,
                    release_program: load_sym(lib, c"clReleaseProgram")?,
                    build_program: load_sym(lib, c"clBuildProgram")?,
                    get_program_build_info: load_sym(lib, c"clGetProgramBuildInfo")?,
                    create_kernel: load_sym(lib, c"clCreateKernel")?,
                    release_kernel: load_sym(lib, c"clReleaseKernel")?,
                    set_kernel_arg: load_sym(lib, c"clSetKernelArg")?,
                    create_buffer: load_sym(lib, c"clCreateBuffer")?,
                    release_mem_object: load_sym(lib, c"clReleaseMemObject")?,
                    enqueue_write_buffer: load_sym(lib, c"clEnqueueWriteBuffer")?,
                    enqueue_read_buffer: load_sym(lib, c"clEnqueueReadBuffer")?,
                    enqueue_nd_range_kernel: load_sym(lib, c"clEnqueueNDRangeKernel")?,
                    flush: load_sym(lib, c"clFlush")?,
                    finish: load_sym(lib, c"clFinish")?,
                })
            })();

            if res.is_err() {
                sys::close_lib(lib);
            }
            res
        }
    }
}

impl Drop for OpenClApi {
    fn drop(&mut self) {
        unsafe {
            sys::close_lib(self.lib);
        }
    }
}

#[inline]
fn cl_check(err: ClInt, context: &'static str) -> Result<()> {
    if err == CL_SUCCESS {
        Ok(())
    } else {
        Err(ImmolateError::OpenCl { code: err, context })
    }
}

// ============================================================================
// Public OpenCL Types and Runner
// ============================================================================

/// Kind of OpenCL compute device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpenClDeviceType {
    Cpu,
    Gpu,
    Accelerator,
    Other,
}

impl fmt::Display for OpenClDeviceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cpu => f.write_str("CPU"),
            Self::Gpu => f.write_str("GPU"),
            Self::Accelerator => f.write_str("Accelerator"),
            Self::Other => f.write_str("Other"),
        }
    }
}

/// Metadata for a detected OpenCL device (`--list_devices`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenClDeviceInfo {
    pub platform_id: usize,
    pub device_id: usize,
    pub platform_name: String,
    pub platform_vendor: String,
    pub platform_version: String,
    pub name: String,
    pub vendor: String,
    pub device_version: String,
    pub device_type: OpenClDeviceType,
    pub compute_units: u32,
    pub clock_frequency_mhz: u32,
    pub supports_fp64: bool,
}

impl fmt::Display for OpenClDeviceInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Platform ID {}, Device ID {}", self.platform_id, self.device_id)?;
        writeln!(f, "Name: {}", self.name)?;
        writeln!(f, "Vendor: {}", self.vendor)?;
        writeln!(f, "Type: {}", self.device_type)?;
        writeln!(f, "Compute Units: {}", self.compute_units)?;
        writeln!(f, "Clock Frequency: {}MHz", self.clock_frequency_mhz)?;
        write!(f, "Double Precision (cl_khr_fp64): {}", self.supports_fp64)
    }
}

/// Source of the OpenCL `filter(instance* inst)` implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenClFilterSource {
    /// A filter name under `filters/<name>.cl` (e.g. `"erratic_flush_five"`).
    Named(String),
    /// A `.cl` filter file at an arbitrary path.
    File(PathBuf),
    /// Inline OpenCL C source containing `long filter(instance* inst) { ... }`.
    Inline(String),
}

/// Configuration for running an OpenCL seed search via `search.cl`.
#[derive(Debug, Clone)]
pub struct OpenClSearchConfig {
    pub filter: OpenClFilterSource,
    pub starting_seed: Seed,
    pub num_seeds: i64,
    pub cutoff: i64,
    pub fixed_cutoff: bool,
    pub cache_size: Option<usize>,
    pub version: Option<GameVersion>,
    pub platform_id: usize,
    pub device_id: usize,
    pub num_groups: usize,
    pub include_dir: Option<PathBuf>,
}

impl Default for OpenClSearchConfig {
    fn default() -> Self {
        Self {
            filter: OpenClFilterSource::Named("erratic_flush_five".to_string()),
            starting_seed: Seed::empty(),
            num_seeds: crate::seed::TOTAL_SEEDS as i64,
            cutoff: 1,
            fixed_cutoff: false,
            cache_size: None,
            version: None,
            platform_id: 0,
            device_id: 0,
            num_groups: 16,
            include_dir: None,
        }
    }
}

/// Execution summary returned by [`run_opencl_search`].
#[derive(Debug, Clone)]
pub struct OpenClSearchSummary {
    pub elapsed: Duration,
    pub final_cutoff: i64,
    pub global_size: usize,
    pub local_size: usize,
    pub device: OpenClDeviceInfo,
}

/// Discovers all OpenCL platforms and devices available on the system.
pub fn list_devices() -> Result<Vec<OpenClDeviceInfo>> {
    let api = OpenClApi::load()?;
    let platforms = get_platforms(&api)?;
    let mut out = Vec::new();
    for (p_idx, &platform) in platforms.iter().enumerate() {
        let platform_name = get_platform_string(&api, platform, CL_PLATFORM_NAME)?;
        let platform_vendor = get_platform_string(&api, platform, CL_PLATFORM_VENDOR)?;
        let platform_version = get_platform_string(&api, platform, CL_PLATFORM_VERSION)?;

        let devices = get_devices(&api, platform)?;
        for (d_idx, &device) in devices.iter().enumerate() {
            out.push(read_device_info(
                &api,
                p_idx,
                d_idx,
                platform_name.clone(),
                platform_vendor.clone(),
                platform_version.clone(),
                device,
            )?);
        }
    }
    Ok(out)
}

/// Lists all `.cl` filter names present in `<repo_dir>/filters`.
pub fn list_cl_filters(repo_dir: Option<&Path>) -> Result<Vec<String>> {
    let root = resolve_repo_dir(repo_dir)?;
    let filters_dir = root.join("filters");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&filters_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("cl") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Compiles and executes Immolate's OpenCL `search` kernel on the selected device.
pub fn run_opencl_search(config: &OpenClSearchConfig) -> Result<OpenClSearchSummary> {
    if config.num_groups == 0 {
        return Err(ImmolateError::InvalidArgument(
            "num_groups must be at least 1".to_string(),
        ));
    }
    if config.num_seeds < 0 {
        return Err(ImmolateError::InvalidArgument(
            "num_seeds must be non-negative".to_string(),
        ));
    }

    let api = OpenClApi::load()?;
    let platforms = get_platforms(&api)?;
    if platforms.is_empty() {
        return Err(ImmolateError::OpenClUnavailable(
            "no OpenCL platforms found".to_string(),
        ));
    }
    let &platform = platforms.get(config.platform_id).ok_or_else(|| {
        ImmolateError::NotFound(format!("OpenCL platform ID {} not found", config.platform_id))
    })?;

    let platform_name = get_platform_string(&api, platform, CL_PLATFORM_NAME)?;
    let platform_vendor = get_platform_string(&api, platform, CL_PLATFORM_VENDOR)?;
    let platform_version = get_platform_string(&api, platform, CL_PLATFORM_VERSION)?;

    let devices = get_devices(&api, platform)?;
    if devices.is_empty() {
        return Err(ImmolateError::OpenClUnavailable(format!(
            "no OpenCL devices found for platform {}",
            config.platform_id
        )));
    }
    let &device = devices.get(config.device_id).ok_or_else(|| {
        ImmolateError::NotFound(format!("OpenCL device ID {} not found", config.device_id))
    })?;

    let device_info = read_device_info(
        &api,
        config.platform_id,
        config.device_id,
        platform_name,
        platform_vendor,
        platform_version,
        device,
    )?;

    let repo_dir = resolve_repo_dir(config.include_dir.as_deref())?;
    let kernel_source = build_kernel_source(&repo_dir, config)?;
    let include_flag = format!("-I \"{}\"", repo_dir.display());
    let include_cstr = CString::new(include_flag).map_err(|e| {
        ImmolateError::InvalidArgument(format!("invalid include path: {e}"))
    })?;

    unsafe {
        let mut err: ClInt = 0;
        let ctx = (api.create_context)(ptr::null(), 1, &device, ptr::null(), ptr::null_mut(), &mut err);
        cl_check(err, "clCreateContext")?;
        let _ctx_guard = ScopeGuard::new(|| {
            (api.release_context)(ctx);
        });

        let queue = (api.create_command_queue)(ctx, device, 0, &mut err);
        cl_check(err, "clCreateCommandQueue")?;
        let _queue_guard = ScopeGuard::new(|| {
            (api.release_command_queue)(queue);
        });

        let src_bytes = kernel_source.as_bytes();
        let src_ptr = src_bytes.as_ptr() as *const c_char;
        let src_len = src_bytes.len();
        let program = (api.create_program_with_source)(ctx, 1, &src_ptr, &src_len, &mut err);
        cl_check(err, "clCreateProgramWithSource")?;
        let _prog_guard = ScopeGuard::new(|| {
            (api.release_program)(program);
        });

        let build_err = (api.build_program)(
            program,
            1,
            &device,
            include_cstr.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
        );
        if build_err == CL_BUILD_PROGRAM_FAILURE {
            let mut log_len: usize = 0;
            let _ = (api.get_program_build_info)(
                program,
                device,
                CL_PROGRAM_BUILD_LOG,
                0,
                ptr::null_mut(),
                &mut log_len,
            );
            let mut buf = vec![0u8; log_len.max(1)];
            let _ = (api.get_program_build_info)(
                program,
                device,
                CL_PROGRAM_BUILD_LOG,
                buf.len(),
                buf.as_mut_ptr() as *mut c_void,
                ptr::null_mut(),
            );
            let log = CStr::from_bytes_until_nul(&buf)
                .map(|c| c.to_string_lossy().into_owned())
                .unwrap_or_else(|_| String::from_utf8_lossy(&buf).into_owned());
            return Err(ImmolateError::OpenClBuildFailure { log });
        }
        cl_check(build_err, "clBuildProgram")?;

        let kernel = (api.create_kernel)(program, c"search".as_ptr(), &mut err);
        cl_check(err, "clCreateKernel")?;
        let _kernel_guard = ScopeGuard::new(|| {
            (api.release_kernel)(kernel);
        });

        let starting_seed_c8: [i8; 8] = config.starting_seed.to_c8();
        let num_seeds: ClLong = config.num_seeds;
        let mut cutoff: ClLong = config.cutoff;

        cl_check(
            (api.set_kernel_arg)(
                kernel,
                0,
                std::mem::size_of::<[i8; 8]>(),
                starting_seed_c8.as_ptr() as *const c_void,
            ),
            "clSetKernelArg(starting_seed)",
        )?;
        cl_check(
            (api.set_kernel_arg)(
                kernel,
                1,
                std::mem::size_of::<ClLong>(),
                &num_seeds as *const ClLong as *const c_void,
            ),
            "clSetKernelArg(num_seeds)",
        )?;

        let cutoff_buf = (api.create_buffer)(
            ctx,
            CL_MEM_READ_WRITE,
            std::mem::size_of::<ClLong>(),
            ptr::null_mut(),
            &mut err,
        );
        cl_check(err, "clCreateBuffer(cutoff)")?;
        let _buf_guard = ScopeGuard::new(|| {
            (api.release_mem_object)(cutoff_buf);
        });

        cl_check(
            (api.enqueue_write_buffer)(
                queue,
                cutoff_buf,
                CL_TRUE,
                0,
                std::mem::size_of::<ClLong>(),
                &cutoff as *const ClLong as *const c_void,
                0,
                ptr::null(),
                ptr::null_mut(),
            ),
            "clEnqueueWriteBuffer(cutoff)",
        )?;
        cl_check(
            (api.set_kernel_arg)(
                kernel,
                2,
                std::mem::size_of::<ClMem>(),
                &cutoff_buf as *const ClMem as *const c_void,
            ),
            "clSetKernelArg(cutoff)",
        )?;

        let local_size = config.num_groups;
        let global_size = config.num_groups * config.num_groups;

        let started = Instant::now();
        cl_check(
            (api.enqueue_nd_range_kernel)(
                queue,
                kernel,
                1,
                ptr::null(),
                &global_size,
                &local_size,
                0,
                ptr::null(),
                ptr::null_mut(),
            ),
            "clEnqueueNDRangeKernel",
        )?;
        cl_check((api.flush)(queue), "clFlush")?;
        cl_check((api.finish)(queue), "clFinish")?;
        let elapsed = started.elapsed();

        cl_check(
            (api.enqueue_read_buffer)(
                queue,
                cutoff_buf,
                CL_TRUE,
                0,
                std::mem::size_of::<ClLong>(),
                &mut cutoff as *mut ClLong as *mut c_void,
                0,
                ptr::null(),
                ptr::null_mut(),
            ),
            "clEnqueueReadBuffer(cutoff)",
        )?;

        Ok(OpenClSearchSummary {
            elapsed,
            final_cutoff: cutoff,
            global_size,
            local_size,
            device: device_info,
        })
    }
}

fn build_kernel_source(repo_dir: &Path, config: &OpenClSearchConfig) -> Result<String> {
    let mut source = String::with_capacity(4096);

    if config.fixed_cutoff {
        source.push_str("#define FIXED_FILTER_CUTOFF\n");
    }
    if let Some(cache_size) = config.cache_size {
        source.push_str(&format!("#define CACHE_SIZE {cache_size}\n"));
    }
    if let Some(ver) = config.version {
        source.push_str(&format!(
            "#define VER1 {}\n#define VER2 {}\n#define VER3 {}\n#define VER4 {}\n#define GAME_VERSION\n",
            ver.v1, ver.v2, ver.v3, ver.v4
        ));
    }

    match &config.filter {
        OpenClFilterSource::Named(name) => {
            let filter_path = repo_dir.join("filters").join(format!("{name}.cl"));
            if !filter_path.is_file() {
                return Err(ImmolateError::NotFound(format!(
                    "filter '{name}' not found at {}",
                    filter_path.display()
                )));
            }
            source.push_str(&format!("#include \"filters/{name}.cl\"\n\n"));
        }
        OpenClFilterSource::File(path) => {
            let contents = std::fs::read_to_string(path)?;
            source.push_str(&contents);
            source.push_str("\n\n");
        }
        OpenClFilterSource::Inline(code) => {
            if !code.contains("immolate.cl") {
                source.push_str("#include \"lib/immolate.cl\"\n");
            }
            source.push_str(code);
            source.push_str("\n\n");
        }
    }

    let search_path = repo_dir.join("search.cl");
    if search_path.is_file() {
        source.push_str(&std::fs::read_to_string(search_path)?);
    } else {
        source.push_str(DEFAULT_SEARCH_CL);
    }

    Ok(source)
}

/// Locates the Immolate root directory containing `lib/immolate.cl`.
pub fn resolve_repo_dir(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(dir) = explicit {
        if dir.join("lib").join("immolate.cl").is_file() {
            return Ok(dir.to_path_buf());
        }
        return Err(ImmolateError::NotFound(format!(
            "Immolate lib/immolate.cl not found in {}",
            dir.display()
        )));
    }

    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
            if let Some(grand) = parent.parent() {
                candidates.push(grand.to_path_buf());
                if let Some(great) = grand.parent() {
                    candidates.push(great.to_path_buf());
                }
            }
        }
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    for cand in candidates {
        if cand.join("lib").join("immolate.cl").is_file() {
            return Ok(cand);
        }
    }

    Err(ImmolateError::NotFound(
        "could not locate Immolate repository directory containing lib/immolate.cl".to_string(),
    ))
}

fn get_platforms(api: &OpenClApi) -> Result<Vec<ClPlatformId>> {
    unsafe {
        let mut count: ClUint = 0;
        cl_check(
            (api.get_platform_ids)(0, ptr::null_mut(), &mut count),
            "clGetPlatformIDs(count)",
        )?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut platforms = vec![ptr::null_mut(); count as usize];
        cl_check(
            (api.get_platform_ids)(count, platforms.as_mut_ptr(), ptr::null_mut()),
            "clGetPlatformIDs(list)",
        )?;
        Ok(platforms)
    }
}

fn get_devices(api: &OpenClApi, platform: ClPlatformId) -> Result<Vec<ClDeviceId>> {
    unsafe {
        let mut count: ClUint = 0;
        cl_check(
            (api.get_device_ids)(platform, CL_DEVICE_TYPE_ALL, 0, ptr::null_mut(), &mut count),
            "clGetDeviceIDs(count)",
        )?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut devices = vec![ptr::null_mut(); count as usize];
        cl_check(
            (api.get_device_ids)(
                platform,
                CL_DEVICE_TYPE_ALL,
                count,
                devices.as_mut_ptr(),
                ptr::null_mut(),
            ),
            "clGetDeviceIDs(list)",
        )?;
        Ok(devices)
    }
}

fn get_platform_string(
    api: &OpenClApi,
    platform: ClPlatformId,
    param: ClPlatformInfo,
) -> Result<String> {
    unsafe {
        let mut size: usize = 0;
        cl_check(
            (api.get_platform_info)(platform, param, 0, ptr::null_mut(), &mut size),
            "clGetPlatformInfo(size)",
        )?;
        let mut buf = vec![0u8; size.max(1)];
        cl_check(
            (api.get_platform_info)(
                platform,
                param,
                buf.len(),
                buf.as_mut_ptr() as *mut c_void,
                ptr::null_mut(),
            ),
            "clGetPlatformInfo(value)",
        )?;
        Ok(cstr_buf_to_string(&buf))
    }
}

fn get_device_string(api: &OpenClApi, device: ClDeviceId, param: ClDeviceInfo) -> Result<String> {
    unsafe {
        let mut size: usize = 0;
        cl_check(
            (api.get_device_info)(device, param, 0, ptr::null_mut(), &mut size),
            "clGetDeviceInfo(size)",
        )?;
        let mut buf = vec![0u8; size.max(1)];
        cl_check(
            (api.get_device_info)(
                device,
                param,
                buf.len(),
                buf.as_mut_ptr() as *mut c_void,
                ptr::null_mut(),
            ),
            "clGetDeviceInfo(value)",
        )?;
        Ok(cstr_buf_to_string(&buf))
    }
}

fn read_device_info(
    api: &OpenClApi,
    platform_id: usize,
    device_id: usize,
    platform_name: String,
    platform_vendor: String,
    platform_version: String,
    device: ClDeviceId,
) -> Result<OpenClDeviceInfo> {
    unsafe {
        let name = get_device_string(api, device, CL_DEVICE_NAME)?;
        let vendor = get_device_string(api, device, CL_DEVICE_VENDOR)?;
        let device_version = get_device_string(api, device, CL_DEVICE_VERSION)?;

        let mut dev_type_bits: ClDeviceType = 0;
        cl_check(
            (api.get_device_info)(
                device,
                CL_DEVICE_TYPE,
                std::mem::size_of::<ClDeviceType>(),
                &mut dev_type_bits as *mut ClDeviceType as *mut c_void,
                ptr::null_mut(),
            ),
            "clGetDeviceInfo(CL_DEVICE_TYPE)",
        )?;
        let device_type = if (dev_type_bits & CL_DEVICE_TYPE_GPU) != 0 {
            OpenClDeviceType::Gpu
        } else if (dev_type_bits & CL_DEVICE_TYPE_CPU) != 0 {
            OpenClDeviceType::Cpu
        } else if (dev_type_bits & CL_DEVICE_TYPE_ACCELERATOR) != 0 {
            OpenClDeviceType::Accelerator
        } else {
            OpenClDeviceType::Other
        };

        let mut compute_units: ClUint = 0;
        cl_check(
            (api.get_device_info)(
                device,
                CL_DEVICE_MAX_COMPUTE_UNITS,
                std::mem::size_of::<ClUint>(),
                &mut compute_units as *mut ClUint as *mut c_void,
                ptr::null_mut(),
            ),
            "clGetDeviceInfo(CL_DEVICE_MAX_COMPUTE_UNITS)",
        )?;

        let mut clock_frequency_mhz: ClUint = 0;
        cl_check(
            (api.get_device_info)(
                device,
                CL_DEVICE_MAX_CLOCK_FREQUENCY,
                std::mem::size_of::<ClUint>(),
                &mut clock_frequency_mhz as *mut ClUint as *mut c_void,
                ptr::null_mut(),
            ),
            "clGetDeviceInfo(CL_DEVICE_MAX_CLOCK_FREQUENCY)",
        )?;

        let mut fp64_cfg: ClUlong = 0;
        let fp64_err = (api.get_device_info)(
            device,
            CL_DEVICE_DOUBLE_FP_CONFIG,
            std::mem::size_of::<ClUlong>(),
            &mut fp64_cfg as *mut ClUlong as *mut c_void,
            ptr::null_mut(),
        );
        let supports_fp64 = fp64_err == CL_SUCCESS && fp64_cfg != 0;

        Ok(OpenClDeviceInfo {
            platform_id,
            device_id,
            platform_name,
            platform_vendor,
            platform_version,
            name,
            vendor,
            device_version,
            device_type,
            compute_units,
            clock_frequency_mhz,
            supports_fp64,
        })
    }
}

fn cstr_buf_to_string(buf: &[u8]) -> String {
    CStr::from_bytes_until_nul(buf)
        .map(|c| c.to_string_lossy().trim().to_string())
        .unwrap_or_else(|_| String::from_utf8_lossy(buf).trim_end_matches('\0').trim().to_string())
}

struct ScopeGuard<F: FnOnce()> {
    func: Option<F>,
}

impl<F: FnOnce()> ScopeGuard<F> {
    fn new(f: F) -> Self {
        Self { func: Some(f) }
    }
}

impl<F: FnOnce()> Drop for ScopeGuard<F> {
    fn drop(&mut self) {
        if let Some(f) = self.func.take() {
            f();
        }
    }
}
