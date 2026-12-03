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
    #[doc = "0x00 - need des"]
    #[inline(always)]
    pub const fn out_data(self) -> OUT_DATA {
        unsafe { <OUT_DATA>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need des"]
    #[inline(always)]
    pub const fn out_data_w1ts(self) -> OUT_DATA_W1TS {
        unsafe { <OUT_DATA_W1TS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need des"]
    #[inline(always)]
    pub const fn out_data_w1tc(self) -> OUT_DATA_W1TC {
        unsafe { <OUT_DATA_W1TC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need des"]
    #[inline(always)]
    pub const fn out_enable(self) -> OUT_ENABLE {
        unsafe { <OUT_ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need des"]
    #[inline(always)]
    pub const fn out_enable_w1ts(self) -> OUT_ENABLE_W1TS {
        unsafe { <OUT_ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need des"]
    #[inline(always)]
    pub const fn out_enable_w1tc(self) -> OUT_ENABLE_W1TC {
        unsafe { <OUT_ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need des"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need des"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need des"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need des"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28..0x48 - need des"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(40 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x48 - need des"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 4, 8) }
    }
    #[doc = "0x48..0x68 - need des"]
    #[inline(always)]
    pub const fn gpio(self, n: usize) -> GPIO {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <GPIO>::from_ptr(self.ptr.wrapping_add(72 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x68 - need des"]
    #[inline(always)]
    pub fn gpio_iter(self) -> crate::ArrayIter<GPIO> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(72), 4, 8) }
    }
    #[doc = "0x68 - need des"]
    #[inline(always)]
    pub const fn status_interrupt(self) -> STATUS_INTERRUPT {
        unsafe { <STATUS_INTERRUPT>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need des"]
    #[inline(always)]
    pub const fn debug_sel0(self) -> DEBUG_SEL0 {
        unsafe { <DEBUG_SEL0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - need des"]
    #[inline(always)]
    pub const fn debug_sel1(self) -> DEBUG_SEL1 {
        unsafe { <DEBUG_SEL1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - need des"]
    #[inline(always)]
    pub const fn lpi2c(self) -> LPI2C {
        unsafe { <LPI2C>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x3fc - need des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](out_data::R), [`W`](out_data::W)."]
pub type OUT_DATA = crate::Reg<out_data::OUT_DATA_SPEC>;
#[doc = "need des"]
pub mod out_data;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](out_data_w1ts::W)."]
pub type OUT_DATA_W1TS = crate::Reg<out_data_w1ts::OUT_DATA_W1TS_SPEC>;
#[doc = "need des"]
pub mod out_data_w1ts;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](out_data_w1tc::W)."]
pub type OUT_DATA_W1TC = crate::Reg<out_data_w1tc::OUT_DATA_W1TC_SPEC>;
#[doc = "need des"]
pub mod out_data_w1tc;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](out_enable::R), [`W`](out_enable::W)."]
pub type OUT_ENABLE = crate::Reg<out_enable::OUT_ENABLE_SPEC>;
#[doc = "need des"]
pub mod out_enable;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](out_enable_w1ts::W)."]
pub type OUT_ENABLE_W1TS = crate::Reg<out_enable_w1ts::OUT_ENABLE_W1TS_SPEC>;
#[doc = "need des"]
pub mod out_enable_w1ts;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](out_enable_w1tc::W)."]
pub type OUT_ENABLE_W1TC = crate::Reg<out_enable_w1tc::OUT_ENABLE_W1TC_SPEC>;
#[doc = "need des"]
pub mod out_enable_w1tc;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "need des"]
pub mod status;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "need des"]
pub mod status_w1ts;
#[doc = "need des\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "need des"]
pub mod status_w1tc;
#[doc = "need des\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "need des"]
pub mod in_;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "need des"]
pub mod pin;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](gpio::R), [`W`](gpio::W)."]
pub type GPIO = crate::Reg<gpio::GPIO_SPEC>;
#[doc = "need des"]
pub mod gpio;
#[doc = "need des\n\nRead-only, reset value `0`. Fields: [`R`](status_interrupt::R)."]
pub type STATUS_INTERRUPT = crate::Reg<status_interrupt::STATUS_INTERRUPT_SPEC>;
#[doc = "need des"]
pub mod status_interrupt;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel0::R), [`W`](debug_sel0::W)."]
pub type DEBUG_SEL0 = crate::Reg<debug_sel0::DEBUG_SEL0_SPEC>;
#[doc = "need des"]
pub mod debug_sel0;
#[doc = "need des\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel1::R), [`W`](debug_sel1::W)."]
pub type DEBUG_SEL1 = crate::Reg<debug_sel1::DEBUG_SEL1_SPEC>;
#[doc = "need des"]
pub mod debug_sel1;
#[doc = "need des\n\nRead-write, reset value `0xc000_0000`. Fields: [`R`](lpi2c::R), [`W`](lpi2c::W)."]
pub type LPI2C = crate::Reg<lpi2c::LPI2C_SPEC>;
#[doc = "need des"]
pub mod lpi2c;
pub use crate::aes::{date, DATE};
