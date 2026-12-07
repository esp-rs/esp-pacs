#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x9c - Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PC, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_SP, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
    #[inline(always)]
    pub const fn cpu(self, n: usize) -> CPU {
        #[allow(clippy::no_effect)]
        [(); 1][n];
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(0 + n * 156).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x9c - Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PC, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_SP, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
    #[inline(always)]
    pub fn cpu_iter(self) -> crate::ArrayIter<CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 156, 1) }
    }
    #[doc = "0x68..0x70 - `¯\\_(ツ)_/¯`"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor(
        self,
        n: usize,
    ) -> CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR>::from_ptr(
                self.ptr.wrapping_add(104 + n * 4).cast(),
            )
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x68..0x70 - `¯\\_(ツ)_/¯`"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_exception_monitor_iter(
        self,
    ) -> crate::ArrayIter<CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(104), 4, 2) }
    }
    #[doc = "0x70 - ASSIST_DEBUG_LOG_SETTING"]
    #[inline(always)]
    pub const fn log_setting(self) -> LOG_SETTING {
        unsafe { <LOG_SETTING>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - ASSIST_DEBUG_LOG_DATA_0_REG"]
    #[inline(always)]
    pub const fn log_data_0(self) -> LOG_DATA_0 {
        unsafe { <LOG_DATA_0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - ASSIST_DEBUG_LOG_DATA_MASK_REG"]
    #[inline(always)]
    pub const fn log_data_mask(self) -> LOG_DATA_MASK {
        unsafe { <LOG_DATA_MASK>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - ASSIST_DEBUG_LOG_MIN_REG"]
    #[inline(always)]
    pub const fn log_min(self) -> LOG_MIN {
        unsafe { <LOG_MIN>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - ASSIST_DEBUG_LOG_MAX_REG"]
    #[inline(always)]
    pub const fn log_max(self) -> LOG_MAX {
        unsafe { <LOG_MAX>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - ASSIST_DEBUG_LOG_MEM_START_REG"]
    #[inline(always)]
    pub const fn log_mem_start(self) -> LOG_MEM_START {
        unsafe { <LOG_MEM_START>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - ASSIST_DEBUG_LOG_MEM_END_REG"]
    #[inline(always)]
    pub const fn log_mem_end(self) -> LOG_MEM_END {
        unsafe { <LOG_MEM_END>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG"]
    #[inline(always)]
    pub const fn log_mem_writing_addr(self) -> LOG_MEM_WRITING_ADDR {
        unsafe { <LOG_MEM_WRITING_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG"]
    #[inline(always)]
    pub const fn log_mem_full_flag(self) -> LOG_MEM_FULL_FLAG {
        unsafe { <LOG_MEM_FULL_FLAG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x1fc - ASSIST_DEBUG_DATE_REG"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PC, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_SP, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
pub use self::cpu::CPU;
#[doc = r"Cluster"]
#[doc = "Cluster CPU%s, containing CORE_?_DEBUG_MODE, CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PC, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_AREA_SP, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_LASTPC_BEFORE_EXCEPTION, CORE_?_MONTR_ENA, CORE_?_RCD_EN, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC"]
pub mod cpu;
#[doc = "`¯\\_(ツ)_/¯`\n\nRead-write, reset value `0`. Fields: [`R`](core_x_iram0_dram0_exception_monitor::R), [`W`](core_x_iram0_dram0_exception_monitor::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR =
    crate::Reg<core_x_iram0_dram0_exception_monitor::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_SPEC>;
#[doc = "`¯\\_(ツ)_/¯`"]
pub mod core_x_iram0_dram0_exception_monitor;
#[doc = "ASSIST_DEBUG_LOG_SETTING\n\nRead-write, reset value `0x80`. Fields: [`R`](log_setting::R), [`W`](log_setting::W)."]
pub type LOG_SETTING = crate::Reg<log_setting::LOG_SETTING_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_SETTING"]
pub mod log_setting;
#[doc = "ASSIST_DEBUG_LOG_DATA_0_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_data_0::R), [`W`](log_data_0::W)."]
pub type LOG_DATA_0 = crate::Reg<log_data_0::LOG_DATA_0_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_DATA_0_REG"]
pub mod log_data_0;
#[doc = "ASSIST_DEBUG_LOG_DATA_MASK_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_data_mask::R), [`W`](log_data_mask::W)."]
pub type LOG_DATA_MASK = crate::Reg<log_data_mask::LOG_DATA_MASK_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_DATA_MASK_REG"]
pub mod log_data_mask;
#[doc = "ASSIST_DEBUG_LOG_MIN_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_min::R), [`W`](log_min::W)."]
pub type LOG_MIN = crate::Reg<log_min::LOG_MIN_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MIN_REG"]
pub mod log_min;
#[doc = "ASSIST_DEBUG_LOG_MAX_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_max::R), [`W`](log_max::W)."]
pub type LOG_MAX = crate::Reg<log_max::LOG_MAX_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MAX_REG"]
pub mod log_max;
#[doc = "ASSIST_DEBUG_LOG_MEM_START_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_start::R), [`W`](log_mem_start::W)."]
pub type LOG_MEM_START = crate::Reg<log_mem_start::LOG_MEM_START_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MEM_START_REG"]
pub mod log_mem_start;
#[doc = "ASSIST_DEBUG_LOG_MEM_END_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_end::R), [`W`](log_mem_end::W)."]
pub type LOG_MEM_END = crate::Reg<log_mem_end::LOG_MEM_END_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MEM_END_REG"]
pub mod log_mem_end;
#[doc = "ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG\n\nRead-only, reset value `0`. Fields: [`R`](log_mem_writing_addr::R)."]
pub type LOG_MEM_WRITING_ADDR = crate::Reg<log_mem_writing_addr::LOG_MEM_WRITING_ADDR_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MEM_WRITING_ADDR_REG"]
pub mod log_mem_writing_addr;
#[doc = "ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_full_flag::R), [`W`](log_mem_full_flag::W)."]
pub type LOG_MEM_FULL_FLAG = crate::Reg<log_mem_full_flag::LOG_MEM_FULL_FLAG_SPEC>;
#[doc = "ASSIST_DEBUG_LOG_MEM_FULL_FLAG_REG"]
pub mod log_mem_full_flag;
pub use crate::aes::{date, DATE};
