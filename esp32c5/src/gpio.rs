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
    #[doc = "0x00 - Strapping pin register"]
    #[inline(always)]
    pub const fn strap(self) -> STRAP {
        unsafe { <STRAP>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - GPIO output register"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - GPIO output set register"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - GPIO output clear register"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - GPIO output register"]
    #[inline(always)]
    pub const fn out1(self) -> OUT1 {
        unsafe { <OUT1>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - GPIO output set register"]
    #[inline(always)]
    pub const fn out1_w1ts(self) -> OUT1_W1TS {
        unsafe { <OUT1_W1TS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - GPIO output clear register"]
    #[inline(always)]
    pub const fn out1_w1tc(self) -> OUT1_W1TC {
        unsafe { <OUT1_W1TC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x34 - GPIO output enable register"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - GPIO output enable set register"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - GPIO output enable clear register"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - GPIO output enable register"]
    #[inline(always)]
    pub const fn enable1(self) -> ENABLE1 {
        unsafe { <ENABLE1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - GPIO output enable set register"]
    #[inline(always)]
    pub const fn enable1_w1ts(self) -> ENABLE1_W1TS {
        unsafe { <ENABLE1_W1TS>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - GPIO output enable clear register"]
    #[inline(always)]
    pub const fn enable1_w1tc(self) -> ENABLE1_W1TC {
        unsafe { <ENABLE1_W1TC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x64 - GPIO input register"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - GPIO input register"]
    #[inline(always)]
    pub const fn in1(self) -> IN1 {
        unsafe { <IN1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x74 - GPIO interrupt status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - GPIO interrupt status set register"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - GPIO interrupt status clear register"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - GPIO interrupt status register"]
    #[inline(always)]
    pub const fn status1(self) -> STATUS1 {
        unsafe { <STATUS1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - GPIO interrupt status set register"]
    #[inline(always)]
    pub const fn status1_w1ts(self) -> STATUS1_W1TS {
        unsafe { <STATUS1_W1TS>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - GPIO interrupt status clear register"]
    #[inline(always)]
    pub const fn status1_w1tc(self) -> STATUS1_W1TC {
        unsafe { <STATUS1_W1TC>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0xa4 - GPIO_PROCPU_INT interrupt status register"]
    #[inline(always)]
    pub const fn pcpu_int(self) -> PCPU_INT {
        unsafe { <PCPU_INT>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - GPIO_SDIO_INT interrupt status register"]
    #[inline(always)]
    pub const fn sdio_int(self) -> SDIO_INT {
        unsafe { <SDIO_INT>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - GPIO_PROCPU_INT interrupt status register"]
    #[inline(always)]
    pub const fn procpu_int1(self) -> PROCPU_INT1 {
        unsafe { <PROCPU_INT1>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - GPIO_SDIO_INT interrupt status register"]
    #[inline(always)]
    pub const fn sdio_int1(self) -> SDIO_INT1 {
        unsafe { <SDIO_INT1>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xc4 - GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next1(self) -> STATUS_NEXT1 {
        unsafe { <STATUS_NEXT1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xd4..0x148 - GPIO%s configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 29][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(212 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd4..0x148 - GPIO%s configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(212), 4, 29) }
    }
    #[doc = "0x148 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin29(self) -> PIN29 {
        unsafe { <PIN29>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin30(self) -> PIN30 {
        unsafe { <PIN30>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin31(self) -> PIN31 {
        unsafe { <PIN31>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin32(self) -> PIN32 {
        unsafe { <PIN32>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x2d4..0x4a4 - Configuration register for input signal %s"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 116][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(724 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2d4..0x4a4 - Configuration register for input signal %s"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(724), 4, 116) }
    }
    #[doc = "0xad4..0xb48 - Configuration register for GPIO%s output"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 29][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2772 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xad4..0xb48 - Configuration register for GPIO%s output"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2772), 4, 29) }
    }
    #[doc = "0xb48 - Configuration register for GPIO$n output"]
    #[inline(always)]
    pub const fn func29_out_sel_cfg(self) -> FUNC29_OUT_SEL_CFG {
        unsafe { <FUNC29_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2888).cast()) }
    }
    #[doc = "0xb4c - Configuration register for GPIO$n output"]
    #[inline(always)]
    pub const fn func30_out_sel_cfg(self) -> FUNC30_OUT_SEL_CFG {
        unsafe { <FUNC30_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2892).cast()) }
    }
    #[doc = "0xb50 - Configuration register for GPIO$n output"]
    #[inline(always)]
    pub const fn func31_out_sel_cfg(self) -> FUNC31_OUT_SEL_CFG {
        unsafe { <FUNC31_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2896).cast()) }
    }
    #[doc = "0xb54 - Configuration register for GPIO$n output"]
    #[inline(always)]
    pub const fn func32_out_sel_cfg(self) -> FUNC32_OUT_SEL_CFG {
        unsafe { <FUNC32_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2900).cast()) }
    }
    #[doc = "0xdf8 - GPIO clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(3576).cast()) }
    }
    #[doc = "0xdfc - GPIO version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(3580).cast()) }
    }
}
#[doc = "Strapping pin register\n\nRead-only, reset value `0`. Fields: [`R`](strap::R)."]
pub type STRAP = crate::Reg<strap::STRAP_SPEC>;
#[doc = "Strapping pin register"]
pub mod strap;
#[doc = "GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "GPIO output register"]
pub mod out;
#[doc = "GPIO output set register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "GPIO output set register"]
pub mod out_w1ts;
#[doc = "GPIO output clear register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "GPIO output clear register"]
pub mod out_w1tc;
#[doc = "GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](out1::R), [`W`](out1::W)."]
pub type OUT1 = crate::Reg<out1::OUT1_SPEC>;
#[doc = "GPIO output register"]
pub mod out1;
#[doc = "GPIO output set register\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1ts::W)."]
pub type OUT1_W1TS = crate::Reg<out1_w1ts::OUT1_W1TS_SPEC>;
#[doc = "GPIO output set register"]
pub mod out1_w1ts;
#[doc = "GPIO output clear register\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1tc::W)."]
pub type OUT1_W1TC = crate::Reg<out1_w1tc::OUT1_W1TC_SPEC>;
#[doc = "GPIO output clear register"]
pub mod out1_w1tc;
#[doc = "GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "GPIO output enable register"]
pub mod enable;
#[doc = "GPIO output enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "GPIO output enable set register"]
pub mod enable_w1ts;
#[doc = "GPIO output enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "GPIO output enable clear register"]
pub mod enable_w1tc;
#[doc = "GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](enable1::R), [`W`](enable1::W)."]
pub type ENABLE1 = crate::Reg<enable1::ENABLE1_SPEC>;
#[doc = "GPIO output enable register"]
pub mod enable1;
#[doc = "GPIO output enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1ts::W)."]
pub type ENABLE1_W1TS = crate::Reg<enable1_w1ts::ENABLE1_W1TS_SPEC>;
#[doc = "GPIO output enable set register"]
pub mod enable1_w1ts;
#[doc = "GPIO output enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1tc::W)."]
pub type ENABLE1_W1TC = crate::Reg<enable1_w1tc::ENABLE1_W1TC_SPEC>;
#[doc = "GPIO output enable clear register"]
pub mod enable1_w1tc;
#[doc = "GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "GPIO input register"]
pub mod in_;
#[doc = "GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in1::R)."]
pub type IN1 = crate::Reg<in1::IN1_SPEC>;
#[doc = "GPIO input register"]
pub mod in1;
#[doc = "GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "GPIO interrupt status register"]
pub mod status;
#[doc = "GPIO interrupt status set register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register"]
pub mod status_w1ts;
#[doc = "GPIO interrupt status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register"]
pub mod status_w1tc;
#[doc = "GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](status1::R), [`W`](status1::W)."]
pub type STATUS1 = crate::Reg<status1::STATUS1_SPEC>;
#[doc = "GPIO interrupt status register"]
pub mod status1;
#[doc = "GPIO interrupt status set register\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1ts::W)."]
pub type STATUS1_W1TS = crate::Reg<status1_w1ts::STATUS1_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register"]
pub mod status1_w1ts;
#[doc = "GPIO interrupt status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1tc::W)."]
pub type STATUS1_W1TC = crate::Reg<status1_w1tc::STATUS1_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register"]
pub mod status1_w1tc;
#[doc = "GPIO_PROCPU_INT interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](pcpu_int::R)."]
pub type PCPU_INT = crate::Reg<pcpu_int::PCPU_INT_SPEC>;
#[doc = "GPIO_PROCPU_INT interrupt status register"]
pub mod pcpu_int;
#[doc = "GPIO_SDIO_INT interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](sdio_int::R)."]
pub type SDIO_INT = crate::Reg<sdio_int::SDIO_INT_SPEC>;
#[doc = "GPIO_SDIO_INT interrupt status register"]
pub mod sdio_int;
#[doc = "GPIO_PROCPU_INT interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](procpu_int1::R)."]
pub type PROCPU_INT1 = crate::Reg<procpu_int1::PROCPU_INT1_SPEC>;
#[doc = "GPIO_PROCPU_INT interrupt status register"]
pub mod procpu_int1;
#[doc = "GPIO_SDIO_INT interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](sdio_int1::R)."]
pub type SDIO_INT1 = crate::Reg<sdio_int1::SDIO_INT1_SPEC>;
#[doc = "GPIO_SDIO_INT interrupt status register"]
pub mod sdio_int1;
#[doc = "GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "GPIO interrupt source register"]
pub mod status_next;
#[doc = "GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next1::R)."]
pub type STATUS_NEXT1 = crate::Reg<status_next1::STATUS_NEXT1_SPEC>;
#[doc = "GPIO interrupt source register"]
pub mod status_next1;
#[doc = "GPIO%s configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "GPIO%s configuration register"]
pub mod pin;
pub use pin as pin29;
pub use pin as pin30;
pub use pin as pin31;
pub use pin as pin32;
pub use PIN as PIN29;
pub use PIN as PIN30;
pub use PIN as PIN31;
pub use PIN as PIN32;
#[doc = "Configuration register for input signal %s\n\nRead-write, reset value `0x60`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "Configuration register for input signal %s"]
pub mod func_in_sel_cfg;
#[doc = "Configuration register for GPIO%s output\n\nRead-write, reset value `0x0100`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for GPIO%s output"]
pub mod func_out_sel_cfg;
#[doc = "Configuration register for GPIO$n output\n\nRead-write, reset value `0x0100`. Fields: [`R`](func29_out_sel_cfg::R), [`W`](func29_out_sel_cfg::W)."]
pub type FUNC29_OUT_SEL_CFG = crate::Reg<func29_out_sel_cfg::FUNC29_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for GPIO$n output"]
pub mod func29_out_sel_cfg;
#[doc = "Configuration register for GPIO$n output\n\nRead-write, reset value `0x0100`. Fields: [`R`](func30_out_sel_cfg::R), [`W`](func30_out_sel_cfg::W)."]
pub type FUNC30_OUT_SEL_CFG = crate::Reg<func30_out_sel_cfg::FUNC30_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for GPIO$n output"]
pub mod func30_out_sel_cfg;
#[doc = "Configuration register for GPIO$n output\n\nRead-write, reset value `0x0100`. Fields: [`R`](func31_out_sel_cfg::R), [`W`](func31_out_sel_cfg::W)."]
pub type FUNC31_OUT_SEL_CFG = crate::Reg<func31_out_sel_cfg::FUNC31_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for GPIO$n output"]
pub mod func31_out_sel_cfg;
#[doc = "Configuration register for GPIO$n output\n\nRead-write, reset value `0x0100`. Fields: [`R`](func32_out_sel_cfg::R), [`W`](func32_out_sel_cfg::W)."]
pub type FUNC32_OUT_SEL_CFG = crate::Reg<func32_out_sel_cfg::FUNC32_OUT_SEL_CFG_SPEC>;
#[doc = "Configuration register for GPIO$n output"]
pub mod func32_out_sel_cfg;
#[doc = "GPIO clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "GPIO clock gate register"]
pub mod clock_gate;
pub use crate::aes::{date, DATE};
