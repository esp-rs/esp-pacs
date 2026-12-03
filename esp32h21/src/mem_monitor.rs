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
    #[doc = "0x00 - log config regsiter"]
    #[inline(always)]
    pub const fn log_setting(self) -> LOG_SETTING {
        unsafe { <LOG_SETTING>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - check data regsiter"]
    #[inline(always)]
    pub const fn log_check_data(self) -> LOG_CHECK_DATA {
        unsafe { <LOG_CHECK_DATA>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - check data mask register"]
    #[inline(always)]
    pub const fn log_data_mask(self) -> LOG_DATA_MASK {
        unsafe { <LOG_DATA_MASK>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - log boundary regsiter"]
    #[inline(always)]
    pub const fn log_min(self) -> LOG_MIN {
        unsafe { <LOG_MIN>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - log boundary regsiter"]
    #[inline(always)]
    pub const fn log_max(self) -> LOG_MAX {
        unsafe { <LOG_MAX>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - log message store range register"]
    #[inline(always)]
    pub const fn log_mem_start(self) -> LOG_MEM_START {
        unsafe { <LOG_MEM_START>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - log message store range register"]
    #[inline(always)]
    pub const fn log_mem_end(self) -> LOG_MEM_END {
        unsafe { <LOG_MEM_END>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - current writing address."]
    #[inline(always)]
    pub const fn log_mem_current_addr(self) -> LOG_MEM_CURRENT_ADDR {
        unsafe { <LOG_MEM_CURRENT_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - writing address update"]
    #[inline(always)]
    pub const fn log_mem_addr_update(self) -> LOG_MEM_ADDR_UPDATE {
        unsafe { <LOG_MEM_ADDR_UPDATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - full flag status register"]
    #[inline(always)]
    pub const fn log_mem_full_flag(self) -> LOG_MEM_FULL_FLAG {
        unsafe { <LOG_MEM_FULL_FLAG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - clock gate force on register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x3fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "log config regsiter\n\nRead-write, reset value `0x80`. Fields: [`R`](log_setting::R), [`W`](log_setting::W)."]
pub type LOG_SETTING = crate::Reg<log_setting::LOG_SETTING_SPEC>;
#[doc = "log config regsiter"]
pub mod log_setting;
#[doc = "check data regsiter\n\nRead-write, reset value `0`. Fields: [`R`](log_check_data::R), [`W`](log_check_data::W)."]
pub type LOG_CHECK_DATA = crate::Reg<log_check_data::LOG_CHECK_DATA_SPEC>;
#[doc = "check data regsiter"]
pub mod log_check_data;
#[doc = "check data mask register\n\nRead-write, reset value `0`. Fields: [`R`](log_data_mask::R), [`W`](log_data_mask::W)."]
pub type LOG_DATA_MASK = crate::Reg<log_data_mask::LOG_DATA_MASK_SPEC>;
#[doc = "check data mask register"]
pub mod log_data_mask;
#[doc = "log boundary regsiter\n\nRead-write, reset value `0`. Fields: [`R`](log_min::R), [`W`](log_min::W)."]
pub type LOG_MIN = crate::Reg<log_min::LOG_MIN_SPEC>;
#[doc = "log boundary regsiter"]
pub mod log_min;
#[doc = "log boundary regsiter\n\nRead-write, reset value `0`. Fields: [`R`](log_max::R), [`W`](log_max::W)."]
pub type LOG_MAX = crate::Reg<log_max::LOG_MAX_SPEC>;
#[doc = "log boundary regsiter"]
pub mod log_max;
#[doc = "log message store range register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_start::R), [`W`](log_mem_start::W)."]
pub type LOG_MEM_START = crate::Reg<log_mem_start::LOG_MEM_START_SPEC>;
#[doc = "log message store range register"]
pub mod log_mem_start;
#[doc = "log message store range register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_end::R), [`W`](log_mem_end::W)."]
pub type LOG_MEM_END = crate::Reg<log_mem_end::LOG_MEM_END_SPEC>;
#[doc = "log message store range register"]
pub mod log_mem_end;
#[doc = "current writing address.\n\nRead-only, reset value `0`. Fields: [`R`](log_mem_current_addr::R)."]
pub type LOG_MEM_CURRENT_ADDR = crate::Reg<log_mem_current_addr::LOG_MEM_CURRENT_ADDR_SPEC>;
#[doc = "current writing address."]
pub mod log_mem_current_addr;
#[doc = "writing address update\n\nWrite-only, reset value `0`. Fields: [`W`](log_mem_addr_update::W)."]
pub type LOG_MEM_ADDR_UPDATE = crate::Reg<log_mem_addr_update::LOG_MEM_ADDR_UPDATE_SPEC>;
#[doc = "writing address update"]
pub mod log_mem_addr_update;
#[doc = "full flag status register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_full_flag::R), [`W`](log_mem_full_flag::W)."]
pub type LOG_MEM_FULL_FLAG = crate::Reg<log_mem_full_flag::LOG_MEM_FULL_FLAG_SPEC>;
#[doc = "full flag status register"]
pub mod log_mem_full_flag;
#[doc = "clock gate force on register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gate force on register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
