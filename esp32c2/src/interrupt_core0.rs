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
    #[doc = "0x00..0xa8 - "]
    #[inline(always)]
    pub const fn core_0_intr_map(self, n: usize) -> CORE_0_INTR_MAP {
        #[allow(clippy::no_effect)]
        [(); 42][n];
        unsafe { <CORE_0_INTR_MAP>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0xa8 - "]
    #[inline(always)]
    pub fn core_0_intr_map_iter(self) -> crate::ArrayIter<CORE_0_INTR_MAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 42) }
    }
    #[doc = "0xac..0xb4 - register description"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CORE_0_INTR_STATUSREG_0` register.</div>"]
    #[inline(always)]
    pub const fn core_0_intr_status(self, n: usize) -> CORE_0_INTR_STATUS {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CORE_0_INTR_STATUS>::from_ptr(self.ptr.wrapping_add(172 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xac..0xb4 - register description"]
    #[inline(always)]
    pub fn core_0_intr_status_iter(self) -> crate::ArrayIter<CORE_0_INTR_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(172), 4, 2) }
    }
    #[doc = "0xb4 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - register description"]
    #[inline(always)]
    pub const fn cpu_int_enable(self) -> CPU_INT_ENABLE {
        unsafe { <CPU_INT_ENABLE>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - register description"]
    #[inline(always)]
    pub const fn cpu_int_type(self) -> CPU_INT_TYPE {
        unsafe { <CPU_INT_TYPE>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - register description"]
    #[inline(always)]
    pub const fn cpu_int_clear(self) -> CPU_INT_CLEAR {
        unsafe { <CPU_INT_CLEAR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - register description"]
    #[inline(always)]
    pub const fn cpu_int_eip_status(self) -> CPU_INT_EIP_STATUS {
        unsafe { <CPU_INT_EIP_STATUS>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8..0x148 - register description"]
    #[inline(always)]
    pub const fn cpu_int_pri(self, n: usize) -> CPU_INT_PRI {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <CPU_INT_PRI>::from_ptr(self.ptr.wrapping_add(200 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc8..0x148 - register description"]
    #[inline(always)]
    pub fn cpu_int_pri_iter(self) -> crate::ArrayIter<CPU_INT_PRI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(200), 4, 32) }
    }
    #[doc = "0x148 - register description"]
    #[inline(always)]
    pub const fn cpu_int_thresh(self) -> CPU_INT_THRESH {
        unsafe { <CPU_INT_THRESH>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x7fc - register description"]
    #[inline(always)]
    pub const fn interrupt_reg_date(self) -> INTERRUPT_REG_DATE {
        unsafe { <INTERRUPT_REG_DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_0_intr_map::R), [`W`](core_0_intr_map::W)."]
pub type CORE_0_INTR_MAP = crate::Reg<core_0_intr_map::CORE_0_INTR_MAP_SPEC>;
#[doc = ""]
pub mod core_0_intr_map;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](core_0_intr_status::R)."]
pub type CORE_0_INTR_STATUS = crate::Reg<core_0_intr_status::CORE_0_INTR_STATUS_SPEC>;
#[doc = "register description"]
pub mod core_0_intr_status;
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_enable::R), [`W`](cpu_int_enable::W)."]
pub type CPU_INT_ENABLE = crate::Reg<cpu_int_enable::CPU_INT_ENABLE_SPEC>;
#[doc = "register description"]
pub mod cpu_int_enable;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_type::R), [`W`](cpu_int_type::W)."]
pub type CPU_INT_TYPE = crate::Reg<cpu_int_type::CPU_INT_TYPE_SPEC>;
#[doc = "register description"]
pub mod cpu_int_type;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_clear::R), [`W`](cpu_int_clear::W)."]
pub type CPU_INT_CLEAR = crate::Reg<cpu_int_clear::CPU_INT_CLEAR_SPEC>;
#[doc = "register description"]
pub mod cpu_int_clear;
#[doc = "register description\n\nRead-only, reset value `0`. Fields: [`R`](cpu_int_eip_status::R)."]
pub type CPU_INT_EIP_STATUS = crate::Reg<cpu_int_eip_status::CPU_INT_EIP_STATUS_SPEC>;
#[doc = "register description"]
pub mod cpu_int_eip_status;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_pri::R), [`W`](cpu_int_pri::W)."]
pub type CPU_INT_PRI = crate::Reg<cpu_int_pri::CPU_INT_PRI_SPEC>;
#[doc = "register description"]
pub mod cpu_int_pri;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_thresh::R), [`W`](cpu_int_thresh::W)."]
pub type CPU_INT_THRESH = crate::Reg<cpu_int_thresh::CPU_INT_THRESH_SPEC>;
#[doc = "register description"]
pub mod cpu_int_thresh;
pub use crate::apb_ctrl::{date as interrupt_reg_date, DATE as INTERRUPT_REG_DATE};
