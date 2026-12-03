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
    #[doc = "0x00..0x120 - Cluster CPU%s, containing CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_DRAM0_EXCEPTION_MONITOR_4, CORE_?_DRAM0_EXCEPTION_MONITOR_5, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_MONTR_ENA, CORE_?_RCD_PDEBUGDATA, CORE_?_RCD_PDEBUGENABLE, CORE_?_RCD_PDEBUGINST, CORE_?_RCD_PDEBUGLS0ADDR, CORE_?_RCD_PDEBUGLS0DATA, CORE_?_RCD_PDEBUGLS0STAT, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSTATUS, CORE_?_RCD_RECORDING, CORE_?_RCD_SP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC, CORE_?_SP_UNSTABLE"]
    #[inline(always)]
    pub const fn cpu(self, n: usize) -> CPU {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(0 + n * 144).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x120 - Cluster CPU%s, containing CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_DRAM0_EXCEPTION_MONITOR_4, CORE_?_DRAM0_EXCEPTION_MONITOR_5, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_MONTR_ENA, CORE_?_RCD_PDEBUGDATA, CORE_?_RCD_PDEBUGENABLE, CORE_?_RCD_PDEBUGINST, CORE_?_RCD_PDEBUGLS0ADDR, CORE_?_RCD_PDEBUGLS0DATA, CORE_?_RCD_PDEBUGLS0STAT, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSTATUS, CORE_?_RCD_RECORDING, CORE_?_RCD_SP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC, CORE_?_SP_UNSTABLE"]
    #[inline(always)]
    pub fn cpu_iter(self) -> crate::ArrayIter<CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 144, 2) }
    }
    #[doc = "0x30 - core0 area sp status register"]
    #[inline(always)]
    pub const fn core_0_area_sp(self) -> CORE_0_AREA_SP {
        unsafe { <CORE_0_AREA_SP>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - core0 area pc status register"]
    #[inline(always)]
    pub const fn core_0_area_pc(self) -> CORE_0_AREA_PC {
        unsafe { <CORE_0_AREA_PC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0xc0 - core1 area pc status register"]
    #[inline(always)]
    pub const fn core_1_area_pc(self) -> CORE_1_AREA_PC {
        unsafe { <CORE_1_AREA_PC>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - core1 area sp status register"]
    #[inline(always)]
    pub const fn core_1_area_sp(self) -> CORE_1_AREA_SP {
        unsafe { <CORE_1_AREA_SP>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0x120..0x128 - `¯\\_(ツ)_/¯`"]
    #[inline(always)]
    pub const fn core_x_iram0_dram0_exception_monitor(
        self,
        n: usize,
    ) -> CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR>::from_ptr(
                self.ptr.wrapping_add(288 + n * 4).cast(),
            )
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x128 - `¯\\_(ツ)_/¯`"]
    #[inline(always)]
    pub fn core_x_iram0_dram0_exception_monitor_iter(
        self,
    ) -> crate::ArrayIter<CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 4, 2) }
    }
    #[doc = "0x128 - log set register"]
    #[inline(always)]
    pub const fn log_setting(self) -> LOG_SETTING {
        unsafe { <LOG_SETTING>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c..0x13c - log check data register"]
    #[inline(always)]
    pub const fn log_data(self, n: usize) -> LOG_DATA {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <LOG_DATA>::from_ptr(self.ptr.wrapping_add(300 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x12c..0x13c - log check data register"]
    #[inline(always)]
    pub fn log_data_iter(self) -> crate::ArrayIter<LOG_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(300), 4, 4) }
    }
    #[doc = "0x13c - log check data mask register"]
    #[inline(always)]
    pub const fn log_data_mask(self) -> LOG_DATA_MASK {
        unsafe { <LOG_DATA_MASK>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - log check region configuration register"]
    #[inline(always)]
    pub const fn log_min(self) -> LOG_MIN {
        unsafe { <LOG_MIN>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - log check region configuration register"]
    #[inline(always)]
    pub const fn log_max(self) -> LOG_MAX {
        unsafe { <LOG_MAX>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - log mem region configuration register"]
    #[inline(always)]
    pub const fn log_mem_start(self) -> LOG_MEM_START {
        unsafe { <LOG_MEM_START>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - log mem region configuration register"]
    #[inline(always)]
    pub const fn log_mem_end(self) -> LOG_MEM_END {
        unsafe { <LOG_MEM_END>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - log mem addr status register"]
    #[inline(always)]
    pub const fn log_mem_writing_addr(self) -> LOG_MEM_WRITING_ADDR {
        unsafe { <LOG_MEM_WRITING_ADDR>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - log mem status register"]
    #[inline(always)]
    pub const fn log_mem_full_flag(self) -> LOG_MEM_FULL_FLAG {
        unsafe { <LOG_MEM_FULL_FLAG>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x1fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Cluster CPU%s, containing CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_DRAM0_EXCEPTION_MONITOR_4, CORE_?_DRAM0_EXCEPTION_MONITOR_5, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_MONTR_ENA, CORE_?_RCD_PDEBUGDATA, CORE_?_RCD_PDEBUGENABLE, CORE_?_RCD_PDEBUGINST, CORE_?_RCD_PDEBUGLS0ADDR, CORE_?_RCD_PDEBUGLS0DATA, CORE_?_RCD_PDEBUGLS0STAT, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSTATUS, CORE_?_RCD_RECORDING, CORE_?_RCD_SP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC, CORE_?_SP_UNSTABLE"]
pub use self::cpu::CPU;
#[doc = r"Cluster"]
#[doc = "Cluster CPU%s, containing CORE_?_AREA_DRAM0_0_MAX, CORE_?_AREA_DRAM0_0_MIN, CORE_?_AREA_DRAM0_1_MAX, CORE_?_AREA_DRAM0_1_MIN, CORE_?_AREA_PIF_0_MAX, CORE_?_AREA_PIF_0_MIN, CORE_?_AREA_PIF_1_MAX, CORE_?_AREA_PIF_1_MIN, CORE_?_DRAM0_EXCEPTION_MONITOR_0, CORE_?_DRAM0_EXCEPTION_MONITOR_1, CORE_?_DRAM0_EXCEPTION_MONITOR_2, CORE_?_DRAM0_EXCEPTION_MONITOR_3, CORE_?_DRAM0_EXCEPTION_MONITOR_4, CORE_?_DRAM0_EXCEPTION_MONITOR_5, CORE_?_INTR_CLR, CORE_?_INTR_ENA, CORE_?_INTR_RAW, CORE_?_IRAM0_EXCEPTION_MONITOR_0, CORE_?_IRAM0_EXCEPTION_MONITOR_1, CORE_?_MONTR_ENA, CORE_?_RCD_PDEBUGDATA, CORE_?_RCD_PDEBUGENABLE, CORE_?_RCD_PDEBUGINST, CORE_?_RCD_PDEBUGLS0ADDR, CORE_?_RCD_PDEBUGLS0DATA, CORE_?_RCD_PDEBUGLS0STAT, CORE_?_RCD_PDEBUGPC, CORE_?_RCD_PDEBUGSTATUS, CORE_?_RCD_RECORDING, CORE_?_RCD_SP, CORE_?_SP_MAX, CORE_?_SP_MIN, CORE_?_SP_PC, CORE_?_SP_UNSTABLE"]
pub mod cpu;
#[doc = "core0 area sp status register\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](core_0_area_sp::R)."]
pub type CORE_0_AREA_SP = crate::Reg<core_0_area_sp::CORE_0_AREA_SP_SPEC>;
#[doc = "core0 area sp status register"]
pub mod core_0_area_sp;
#[doc = "core0 area pc status register\n\nRead-only, reset value `0`. Fields: [`R`](core_0_area_pc::R)."]
pub type CORE_0_AREA_PC = crate::Reg<core_0_area_pc::CORE_0_AREA_PC_SPEC>;
#[doc = "core0 area pc status register"]
pub mod core_0_area_pc;
pub use core_0_area_pc as core_1_area_pc;
pub use CORE_0_AREA_PC as CORE_1_AREA_PC;
#[doc = "core1 area sp status register\n\nRead-only, reset value `0`. Fields: [`R`](core_1_area_sp::R)."]
pub type CORE_1_AREA_SP = crate::Reg<core_1_area_sp::CORE_1_AREA_SP_SPEC>;
#[doc = "core1 area sp status register"]
pub mod core_1_area_sp;
#[doc = "`¯\\_(ツ)_/¯`\n\nRead-write, reset value `0x000f_ffff`. Fields: [`R`](core_x_iram0_dram0_exception_monitor::R), [`W`](core_x_iram0_dram0_exception_monitor::W)."]
pub type CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR =
    crate::Reg<core_x_iram0_dram0_exception_monitor::CORE_X_IRAM0_DRAM0_EXCEPTION_MONITOR_SPEC>;
#[doc = "`¯\\_(ツ)_/¯`"]
pub mod core_x_iram0_dram0_exception_monitor;
#[doc = "log set register\n\nRead-write, reset value `0x40`. Fields: [`R`](log_setting::R), [`W`](log_setting::W)."]
pub type LOG_SETTING = crate::Reg<log_setting::LOG_SETTING_SPEC>;
#[doc = "log set register"]
pub mod log_setting;
#[doc = "log check data register\n\nRead-write, reset value `0`. Fields: [`R`](log_data::R), [`W`](log_data::W)."]
pub type LOG_DATA = crate::Reg<log_data::LOG_DATA_SPEC>;
#[doc = "log check data register"]
pub mod log_data;
#[doc = "log check data mask register\n\nRead-write, reset value `0`. Fields: [`R`](log_data_mask::R), [`W`](log_data_mask::W)."]
pub type LOG_DATA_MASK = crate::Reg<log_data_mask::LOG_DATA_MASK_SPEC>;
#[doc = "log check data mask register"]
pub mod log_data_mask;
#[doc = "log check region configuration register\n\nRead-write, reset value `0`. Fields: [`R`](log_min::R), [`W`](log_min::W)."]
pub type LOG_MIN = crate::Reg<log_min::LOG_MIN_SPEC>;
#[doc = "log check region configuration register"]
pub mod log_min;
#[doc = "log check region configuration register\n\nRead-write, reset value `0`. Fields: [`R`](log_max::R), [`W`](log_max::W)."]
pub type LOG_MAX = crate::Reg<log_max::LOG_MAX_SPEC>;
#[doc = "log check region configuration register"]
pub mod log_max;
#[doc = "log mem region configuration register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_start::R), [`W`](log_mem_start::W)."]
pub type LOG_MEM_START = crate::Reg<log_mem_start::LOG_MEM_START_SPEC>;
#[doc = "log mem region configuration register"]
pub mod log_mem_start;
#[doc = "log mem region configuration register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_end::R), [`W`](log_mem_end::W)."]
pub type LOG_MEM_END = crate::Reg<log_mem_end::LOG_MEM_END_SPEC>;
#[doc = "log mem region configuration register"]
pub mod log_mem_end;
#[doc = "log mem addr status register\n\nRead-only, reset value `0`. Fields: [`R`](log_mem_writing_addr::R)."]
pub type LOG_MEM_WRITING_ADDR = crate::Reg<log_mem_writing_addr::LOG_MEM_WRITING_ADDR_SPEC>;
#[doc = "log mem addr status register"]
pub mod log_mem_writing_addr;
#[doc = "log mem status register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_full_flag::R), [`W`](log_mem_full_flag::W)."]
pub type LOG_MEM_FULL_FLAG = crate::Reg<log_mem_full_flag::LOG_MEM_FULL_FLAG_SPEC>;
#[doc = "log mem status register"]
pub mod log_mem_full_flag;
pub use crate::aes::{date, DATE};
