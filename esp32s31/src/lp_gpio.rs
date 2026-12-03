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
    #[doc = "0x04 - LP_GPIO output register"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - LP_GPIO output set register"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - LP_GPIO output clear register"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - LP_GPIO output enable register"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - LP_GPIO output enable set register"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - LP_GPIO output enable clear register"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - LP_GPIO input register"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - LP_GPIO interrupt status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - LP_GPIO interrupt status set register"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - LP_GPIO interrupt status clear register"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - LP_GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30..0x50 - LP_GPIO%s configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x50 - LP_GPIO%s configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 8) }
    }
    #[doc = "0xb0..0xd4 - Configuration register for input signal %s"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 9][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(176 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xb0..0xd4 - Configuration register for input signal %s"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(176), 4, 9) }
    }
    #[doc = "0x2b0..0x2d0 - Configuration register for LP_GPIO%s output"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(688 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2b0..0x2d0 - Configuration register for LP_GPIO%s output"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(688), 4, 8) }
    }
    #[doc = "0x3f8 - LP_GPIO clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - LP_GPIO version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "LP_GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "LP_GPIO output register"]
pub mod out;
#[doc = "LP_GPIO output set register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "LP_GPIO output set register"]
pub mod out_w1ts;
#[doc = "LP_GPIO output clear register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "LP_GPIO output clear register"]
pub mod out_w1tc;
#[doc = "LP_GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "LP_GPIO output enable register"]
pub mod enable;
#[doc = "LP_GPIO output enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "LP_GPIO output enable set register"]
pub mod enable_w1ts;
#[doc = "LP_GPIO output enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "LP_GPIO output enable clear register"]
pub mod enable_w1tc;
#[doc = "LP_GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "LP_GPIO input register"]
pub mod in_;
#[doc = "LP_GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "LP_GPIO interrupt status register"]
pub mod status;
#[doc = "LP_GPIO interrupt status set register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "LP_GPIO interrupt status set register"]
pub mod status_w1ts;
#[doc = "LP_GPIO interrupt status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "LP_GPIO interrupt status clear register"]
pub mod status_w1tc;
#[doc = "LP_GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "LP_GPIO interrupt source register"]
pub mod status_next;
#[doc = "LP_GPIO%s configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "LP_GPIO%s configuration register"]
pub mod pin;
#[doc = "Configuration register for input signal %s\n\nRead-write, reset value `0x08`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "Configuration register for input signal %s"]
pub mod func_in_sel_cfg;
#[doc = "Configuration register for LP_GPIO%s output\n\nRead-write, reset value `0x20`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for LP_GPIO%s output"]
pub mod func_out_sel_cfg;
#[doc = "LP_GPIO clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "LP_GPIO clock gate register"]
pub mod clock_gate;
#[doc = "LP_GPIO version register\n\nRead-write, reset value `0x0250_7040`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "LP_GPIO version register"]
pub mod date;
