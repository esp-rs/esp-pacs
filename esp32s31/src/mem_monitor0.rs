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
    #[doc = "0x00 - Bus access logging configuration register"]
    #[inline(always)]
    pub const fn log_setting(self) -> LOG_SETTING {
        unsafe { <LOG_SETTING>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Bus access logging configuration register"]
    #[inline(always)]
    pub const fn log_setting1(self) -> LOG_SETTING1 {
        unsafe { <LOG_SETTING1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Configures monitored data in Bus access logging"]
    #[inline(always)]
    pub const fn log_check_data(self) -> LOG_CHECK_DATA {
        unsafe { <LOG_CHECK_DATA>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Configures masked data in Bus access logging"]
    #[inline(always)]
    pub const fn log_data_mask(self) -> LOG_DATA_MASK {
        unsafe { <LOG_DATA_MASK>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Configures monitored address space in Bus access logging"]
    #[inline(always)]
    pub const fn log_min(self) -> LOG_MIN {
        unsafe { <LOG_MIN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configures monitored address space in Bus access logging"]
    #[inline(always)]
    pub const fn log_max(self) -> LOG_MAX {
        unsafe { <LOG_MAX>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master."]
    #[inline(always)]
    pub const fn log_mon_addr_update_0(self) -> LOG_MON_ADDR_UPDATE_0 {
        unsafe { <LOG_MON_ADDR_UPDATE_0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master."]
    #[inline(always)]
    pub const fn log_mon_addr_update_1(self) -> LOG_MON_ADDR_UPDATE_1 {
        unsafe { <LOG_MON_ADDR_UPDATE_1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configures the starting address of the storage memory for recorded data"]
    #[inline(always)]
    pub const fn log_mem_start(self) -> LOG_MEM_START {
        unsafe { <LOG_MEM_START>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configures the end address of the storage memory for recorded data"]
    #[inline(always)]
    pub const fn log_mem_end(self) -> LOG_MEM_END {
        unsafe { <LOG_MEM_END>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Represents the address for the next write"]
    #[inline(always)]
    pub const fn log_mem_current_addr(self) -> LOG_MEM_CURRENT_ADDR {
        unsafe { <LOG_MEM_CURRENT_ADDR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Updates the address for the next write with the starting address for the recorded data"]
    #[inline(always)]
    pub const fn log_mem_addr_update(self) -> LOG_MEM_ADDR_UPDATE {
        unsafe { <LOG_MEM_ADDR_UPDATE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Logging overflow status register"]
    #[inline(always)]
    pub const fn log_mem_full_flag(self) -> LOG_MEM_FULL_FLAG {
        unsafe { <LOG_MEM_FULL_FLAG>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Register clock control"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Bus access logging configuration register\n\nRead-write, reset value `0x10`. Fields: [`R`](log_setting::R), [`W`](log_setting::W)."]
pub type LOG_SETTING = crate::Reg<log_setting::LOG_SETTING_SPEC>;
#[doc = "Bus access logging configuration register"]
pub mod log_setting;
#[doc = "Bus access logging configuration register\n\nRead-write, reset value `0`. Fields: [`R`](log_setting1::R), [`W`](log_setting1::W)."]
pub type LOG_SETTING1 = crate::Reg<log_setting1::LOG_SETTING1_SPEC>;
#[doc = "Bus access logging configuration register"]
pub mod log_setting1;
#[doc = "Configures monitored data in Bus access logging\n\nRead-write, reset value `0`. Fields: [`R`](log_check_data::R), [`W`](log_check_data::W)."]
pub type LOG_CHECK_DATA = crate::Reg<log_check_data::LOG_CHECK_DATA_SPEC>;
#[doc = "Configures monitored data in Bus access logging"]
pub mod log_check_data;
#[doc = "Configures masked data in Bus access logging\n\nRead-write, reset value `0`. Fields: [`R`](log_data_mask::R), [`W`](log_data_mask::W)."]
pub type LOG_DATA_MASK = crate::Reg<log_data_mask::LOG_DATA_MASK_SPEC>;
#[doc = "Configures masked data in Bus access logging"]
pub mod log_data_mask;
#[doc = "Configures monitored address space in Bus access logging\n\nRead-write, reset value `0`. Fields: [`R`](log_min::R), [`W`](log_min::W)."]
pub type LOG_MIN = crate::Reg<log_min::LOG_MIN_SPEC>;
#[doc = "Configures monitored address space in Bus access logging"]
pub mod log_min;
#[doc = "Configures monitored address space in Bus access logging\n\nRead-write, reset value `0`. Fields: [`R`](log_max::R), [`W`](log_max::W)."]
pub type LOG_MAX = crate::Reg<log_max::LOG_MAX_SPEC>;
#[doc = "Configures monitored address space in Bus access logging"]
pub mod log_max;
#[doc = "Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master.\n\nWrite-only, reset value `0`. Fields: [`W`](log_mon_addr_update_0::W)."]
pub type LOG_MON_ADDR_UPDATE_0 = crate::Reg<log_mon_addr_update_0::LOG_MON_ADDR_UPDATE_0_SPEC>;
#[doc = "Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master."]
pub mod log_mon_addr_update_0;
#[doc = "Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master.\n\nWrite-only, reset value `0`. Fields: [`W`](log_mon_addr_update_1::W)."]
pub type LOG_MON_ADDR_UPDATE_1 = crate::Reg<log_mon_addr_update_1::LOG_MON_ADDR_UPDATE_1_SPEC>;
#[doc = "Configures the address space of from MEM_MONITOR_LOG_MIN_REG to MEM_MONITOR_LOG_MAX_REG as the monitored address space of the certain master."]
pub mod log_mon_addr_update_1;
#[doc = "Configures the starting address of the storage memory for recorded data\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_start::R), [`W`](log_mem_start::W)."]
pub type LOG_MEM_START = crate::Reg<log_mem_start::LOG_MEM_START_SPEC>;
#[doc = "Configures the starting address of the storage memory for recorded data"]
pub mod log_mem_start;
#[doc = "Configures the end address of the storage memory for recorded data\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_end::R), [`W`](log_mem_end::W)."]
pub type LOG_MEM_END = crate::Reg<log_mem_end::LOG_MEM_END_SPEC>;
#[doc = "Configures the end address of the storage memory for recorded data"]
pub mod log_mem_end;
#[doc = "Represents the address for the next write\n\nRead-only, reset value `0`. Fields: [`R`](log_mem_current_addr::R)."]
pub type LOG_MEM_CURRENT_ADDR = crate::Reg<log_mem_current_addr::LOG_MEM_CURRENT_ADDR_SPEC>;
#[doc = "Represents the address for the next write"]
pub mod log_mem_current_addr;
#[doc = "Updates the address for the next write with the starting address for the recorded data\n\nWrite-only, reset value `0`. Fields: [`W`](log_mem_addr_update::W)."]
pub type LOG_MEM_ADDR_UPDATE = crate::Reg<log_mem_addr_update::LOG_MEM_ADDR_UPDATE_SPEC>;
#[doc = "Updates the address for the next write with the starting address for the recorded data"]
pub mod log_mem_addr_update;
#[doc = "Logging overflow status register\n\nRead-write, reset value `0`. Fields: [`R`](log_mem_full_flag::R), [`W`](log_mem_full_flag::W)."]
pub type LOG_MEM_FULL_FLAG = crate::Reg<log_mem_full_flag::LOG_MEM_FULL_FLAG_SPEC>;
#[doc = "Logging overflow status register"]
pub mod log_mem_full_flag;
#[doc = "Register clock control\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Register clock control"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0230_8140`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
