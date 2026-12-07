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
    #[doc = "0x00 - register description"]
    #[inline(always)]
    pub const fn cpu_int_enable(self) -> CPU_INT_ENABLE {
        unsafe { <CPU_INT_ENABLE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - register description"]
    #[inline(always)]
    pub const fn cpu_int_type(self) -> CPU_INT_TYPE {
        unsafe { <CPU_INT_TYPE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - register description"]
    #[inline(always)]
    pub const fn cpu_int_eip_status(self) -> CPU_INT_EIP_STATUS {
        unsafe { <CPU_INT_EIP_STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c..0x8c - register description"]
    #[inline(always)]
    pub const fn cpu_int_pri(self, n: usize) -> CPU_INT_PRI {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <CPU_INT_PRI>::from_ptr(self.ptr.wrapping_add(12 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x8c - register description"]
    #[inline(always)]
    pub fn cpu_int_pri_iter(self) -> crate::ArrayIter<CPU_INT_PRI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 4, 32) }
    }
    #[doc = "0x8c - register description"]
    #[inline(always)]
    pub const fn cpu_int_thresh(self) -> CPU_INT_THRESH {
        unsafe { <CPU_INT_THRESH>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90..0xa0 - register description"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(144 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x90..0xa0 - register description"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(144), 4, 4) }
    }
    #[doc = "0xa0 - register description"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - register description"]
    #[inline(always)]
    pub const fn cpu_int_clear(self) -> CPU_INT_CLEAR {
        unsafe { <CPU_INT_CLEAR>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - redcy eco register."]
    #[inline(always)]
    pub const fn rnd_eco(self) -> RND_ECO {
        unsafe { <RND_ECO>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - redcy eco low register."]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0x3fc - redcy eco high register."]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_enable::R), [`W`](cpu_int_enable::W)."]
pub type CPU_INT_ENABLE = crate::Reg<cpu_int_enable::CPU_INT_ENABLE_SPEC>;
#[doc = "register description"]
pub mod cpu_int_enable;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_type::R), [`W`](cpu_int_type::W)."]
pub type CPU_INT_TYPE = crate::Reg<cpu_int_type::CPU_INT_TYPE_SPEC>;
#[doc = "register description"]
pub mod cpu_int_type;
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
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = "register description"]
pub mod cpu_intr_from_cpu;
pub use crate::dma::{date, DATE};
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_int_clear::R), [`W`](cpu_int_clear::W)."]
pub type CPU_INT_CLEAR = crate::Reg<cpu_int_clear::CPU_INT_CLEAR_SPEC>;
#[doc = "register description"]
pub mod cpu_int_clear;
#[doc = "redcy eco register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco::R), [`W`](rnd_eco::W)."]
pub type RND_ECO = crate::Reg<rnd_eco::RND_ECO_SPEC>;
#[doc = "redcy eco register."]
pub mod rnd_eco;
#[doc = "redcy eco low register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "redcy eco low register."]
pub mod rnd_eco_low;
#[doc = "redcy eco high register.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "redcy eco high register."]
pub mod rnd_eco_high;
