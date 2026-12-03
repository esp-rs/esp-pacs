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
    #[doc = "0x90..0xa0 - CPU_INTR_FROM_CPU_%s mapping register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(144 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x90..0xa0 - CPU_INTR_FROM_CPU_%s mapping register"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(144), 4, 4) }
    }
    #[doc = "0xa0 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - register description"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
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
#[doc = "CPU_INTR_FROM_CPU_%s mapping register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = "CPU_INTR_FROM_CPU_%s mapping register"]
pub mod cpu_intr_from_cpu;
pub use crate::aes::{date, DATE};
#[doc = "register description\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "register description"]
pub mod clock_gate;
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
