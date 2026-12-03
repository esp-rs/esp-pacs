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
    #[doc = "0x1c - GPIO output register"]
    #[inline(always)]
    pub const fn out2(self) -> OUT2 {
        unsafe { <OUT2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - GPIO output set register"]
    #[inline(always)]
    pub const fn out2_w1ts(self) -> OUT2_W1TS {
        unsafe { <OUT2_W1TS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - GPIO output clear register"]
    #[inline(always)]
    pub const fn out2_w1tc(self) -> OUT2_W1TC {
        unsafe { <OUT2_W1TC>::from_ptr(self.ptr.wrapping_add(36).cast()) }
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
    #[doc = "0x4c - GPIO output enable register"]
    #[inline(always)]
    pub const fn enable2(self) -> ENABLE2 {
        unsafe { <ENABLE2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - GPIO output enable set register"]
    #[inline(always)]
    pub const fn enable2_w1ts(self) -> ENABLE2_W1TS {
        unsafe { <ENABLE2_W1TS>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - GPIO output enable clear register"]
    #[inline(always)]
    pub const fn enable2_w1tc(self) -> ENABLE2_W1TC {
        unsafe { <ENABLE2_W1TC>::from_ptr(self.ptr.wrapping_add(84).cast()) }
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
    #[doc = "0x6c - GPIO input register"]
    #[inline(always)]
    pub const fn in2(self) -> IN2 {
        unsafe { <IN2>::from_ptr(self.ptr.wrapping_add(108).cast()) }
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
    #[doc = "0x8c - GPIO interrupt status register"]
    #[inline(always)]
    pub const fn status2(self) -> STATUS2 {
        unsafe { <STATUS2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - GPIO interrupt status set register"]
    #[inline(always)]
    pub const fn status2_w1ts(self) -> STATUS2_W1TS {
        unsafe { <STATUS2_W1TS>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - GPIO interrupt status clear register"]
    #[inline(always)]
    pub const fn status2_w1tc(self) -> STATUS2_W1TC {
        unsafe { <STATUS2_W1TC>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0xa4 - GPIO_INT_0 interrupt status register"]
    #[inline(always)]
    pub const fn intr_0(self) -> INTR_0 {
        unsafe { <INTR_0>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - GPIO_INT_1 interrupt status register"]
    #[inline(always)]
    pub const fn intr_1(self) -> INTR_1 {
        unsafe { <INTR_1>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - GPIO_INT_2 interrupt status register"]
    #[inline(always)]
    pub const fn intr_2(self) -> INTR_2 {
        unsafe { <INTR_2>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - GPIO_INT_3 interrupt status register"]
    #[inline(always)]
    pub const fn intr_3(self) -> INTR_3 {
        unsafe { <INTR_3>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - GPIO_INT_0 interrupt status register"]
    #[inline(always)]
    pub const fn intr1_0(self) -> INTR1_0 {
        unsafe { <INTR1_0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - GPIO_INT_1 interrupt status register"]
    #[inline(always)]
    pub const fn intr1_1(self) -> INTR1_1 {
        unsafe { <INTR1_1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - GPIO_INT_2 interrupt status register"]
    #[inline(always)]
    pub const fn intr1_2(self) -> INTR1_2 {
        unsafe { <INTR1_2>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - GPIO_INT_3 interrupt status register"]
    #[inline(always)]
    pub const fn intr1_3(self) -> INTR1_3 {
        unsafe { <INTR1_3>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - GPIO_INT_0 interrupt status register"]
    #[inline(always)]
    pub const fn intr2_0(self) -> INTR2_0 {
        unsafe { <INTR2_0>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - GPIO_INT_1 interrupt status register"]
    #[inline(always)]
    pub const fn intr2_1(self) -> INTR2_1 {
        unsafe { <INTR2_1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - GPIO_INT_2 interrupt status register"]
    #[inline(always)]
    pub const fn intr2_2(self) -> INTR2_2 {
        unsafe { <INTR2_2>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - GPIO_INT_3 interrupt status register"]
    #[inline(always)]
    pub const fn intr2_3(self) -> INTR2_3 {
        unsafe { <INTR2_3>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xe4 - GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next1(self) -> STATUS_NEXT1 {
        unsafe { <STATUS_NEXT1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - GPIO interrupt source register"]
    #[inline(always)]
    pub const fn status_next2(self) -> STATUS_NEXT2 {
        unsafe { <STATUS_NEXT2>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf4..0x1f0 - GPIO%s configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 63][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(244 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf4..0x1f0 - GPIO%s configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(244), 4, 63) }
    }
    #[doc = "0x1f0 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin63(self) -> PIN63 {
        unsafe { <PIN63>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin64(self) -> PIN64 {
        unsafe { <PIN64>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin65(self) -> PIN65 {
        unsafe { <PIN65>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - GPIO$n configuration register"]
    #[inline(always)]
    pub const fn pin66(self) -> PIN66 {
        unsafe { <PIN66>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x2f4..0x6f4 - GPIO input function configuration register"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 256][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(756 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2f4..0x6f4 - GPIO input function configuration register"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(756), 4, 256) }
    }
    #[doc = "0xaf4..0xc00 - GPIO output function configuration register"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 67][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(2804 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xaf4..0xc00 - GPIO output function configuration register"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(2804), 4, 67) }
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
#[doc = "GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](out2::R), [`W`](out2::W)."]
pub type OUT2 = crate::Reg<out2::OUT2_SPEC>;
#[doc = "GPIO output register"]
pub mod out2;
#[doc = "GPIO output set register\n\nWrite-only, reset value `0`. Fields: [`W`](out2_w1ts::W)."]
pub type OUT2_W1TS = crate::Reg<out2_w1ts::OUT2_W1TS_SPEC>;
#[doc = "GPIO output set register"]
pub mod out2_w1ts;
#[doc = "GPIO output clear register\n\nWrite-only, reset value `0`. Fields: [`W`](out2_w1tc::W)."]
pub type OUT2_W1TC = crate::Reg<out2_w1tc::OUT2_W1TC_SPEC>;
#[doc = "GPIO output clear register"]
pub mod out2_w1tc;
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
#[doc = "GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](enable2::R), [`W`](enable2::W)."]
pub type ENABLE2 = crate::Reg<enable2::ENABLE2_SPEC>;
#[doc = "GPIO output enable register"]
pub mod enable2;
#[doc = "GPIO output enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](enable2_w1ts::W)."]
pub type ENABLE2_W1TS = crate::Reg<enable2_w1ts::ENABLE2_W1TS_SPEC>;
#[doc = "GPIO output enable set register"]
pub mod enable2_w1ts;
#[doc = "GPIO output enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable2_w1tc::W)."]
pub type ENABLE2_W1TC = crate::Reg<enable2_w1tc::ENABLE2_W1TC_SPEC>;
#[doc = "GPIO output enable clear register"]
pub mod enable2_w1tc;
#[doc = "GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "GPIO input register"]
pub mod in_;
#[doc = "GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in1::R)."]
pub type IN1 = crate::Reg<in1::IN1_SPEC>;
#[doc = "GPIO input register"]
pub mod in1;
#[doc = "GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in2::R)."]
pub type IN2 = crate::Reg<in2::IN2_SPEC>;
#[doc = "GPIO input register"]
pub mod in2;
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
#[doc = "GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](status2::R), [`W`](status2::W)."]
pub type STATUS2 = crate::Reg<status2::STATUS2_SPEC>;
#[doc = "GPIO interrupt status register"]
pub mod status2;
#[doc = "GPIO interrupt status set register\n\nWrite-only, reset value `0`. Fields: [`W`](status2_w1ts::W)."]
pub type STATUS2_W1TS = crate::Reg<status2_w1ts::STATUS2_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register"]
pub mod status2_w1ts;
#[doc = "GPIO interrupt status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status2_w1tc::W)."]
pub type STATUS2_W1TC = crate::Reg<status2_w1tc::STATUS2_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register"]
pub mod status2_w1tc;
#[doc = "GPIO_INT_0 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_0::R)."]
pub type INTR_0 = crate::Reg<intr_0::INTR_0_SPEC>;
#[doc = "GPIO_INT_0 interrupt status register"]
pub mod intr_0;
#[doc = "GPIO_INT_1 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_1::R)."]
pub type INTR_1 = crate::Reg<intr_1::INTR_1_SPEC>;
#[doc = "GPIO_INT_1 interrupt status register"]
pub mod intr_1;
#[doc = "GPIO_INT_2 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_2::R)."]
pub type INTR_2 = crate::Reg<intr_2::INTR_2_SPEC>;
#[doc = "GPIO_INT_2 interrupt status register"]
pub mod intr_2;
#[doc = "GPIO_INT_3 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_3::R)."]
pub type INTR_3 = crate::Reg<intr_3::INTR_3_SPEC>;
#[doc = "GPIO_INT_3 interrupt status register"]
pub mod intr_3;
#[doc = "GPIO_INT_0 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr1_0::R)."]
pub type INTR1_0 = crate::Reg<intr1_0::INTR1_0_SPEC>;
#[doc = "GPIO_INT_0 interrupt status register"]
pub mod intr1_0;
#[doc = "GPIO_INT_1 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr1_1::R)."]
pub type INTR1_1 = crate::Reg<intr1_1::INTR1_1_SPEC>;
#[doc = "GPIO_INT_1 interrupt status register"]
pub mod intr1_1;
#[doc = "GPIO_INT_2 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr1_2::R)."]
pub type INTR1_2 = crate::Reg<intr1_2::INTR1_2_SPEC>;
#[doc = "GPIO_INT_2 interrupt status register"]
pub mod intr1_2;
#[doc = "GPIO_INT_3 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr1_3::R)."]
pub type INTR1_3 = crate::Reg<intr1_3::INTR1_3_SPEC>;
#[doc = "GPIO_INT_3 interrupt status register"]
pub mod intr1_3;
#[doc = "GPIO_INT_0 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr2_0::R)."]
pub type INTR2_0 = crate::Reg<intr2_0::INTR2_0_SPEC>;
#[doc = "GPIO_INT_0 interrupt status register"]
pub mod intr2_0;
#[doc = "GPIO_INT_1 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr2_1::R)."]
pub type INTR2_1 = crate::Reg<intr2_1::INTR2_1_SPEC>;
#[doc = "GPIO_INT_1 interrupt status register"]
pub mod intr2_1;
#[doc = "GPIO_INT_2 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr2_2::R)."]
pub type INTR2_2 = crate::Reg<intr2_2::INTR2_2_SPEC>;
#[doc = "GPIO_INT_2 interrupt status register"]
pub mod intr2_2;
#[doc = "GPIO_INT_3 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr2_3::R)."]
pub type INTR2_3 = crate::Reg<intr2_3::INTR2_3_SPEC>;
#[doc = "GPIO_INT_3 interrupt status register"]
pub mod intr2_3;
#[doc = "GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "GPIO interrupt source register"]
pub mod status_next;
#[doc = "GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next1::R)."]
pub type STATUS_NEXT1 = crate::Reg<status_next1::STATUS_NEXT1_SPEC>;
#[doc = "GPIO interrupt source register"]
pub mod status_next1;
#[doc = "GPIO interrupt source register\n\nRead-only, reset value `0`. Fields: [`R`](status_next2::R)."]
pub type STATUS_NEXT2 = crate::Reg<status_next2::STATUS_NEXT2_SPEC>;
#[doc = "GPIO interrupt source register"]
pub mod status_next2;
#[doc = "GPIO%s configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "GPIO%s configuration register"]
pub mod pin;
pub use pin as pin63;
pub use pin as pin64;
pub use pin as pin65;
pub use pin as pin66;
pub use PIN as PIN63;
pub use PIN as PIN64;
pub use PIN as PIN65;
pub use PIN as PIN66;
#[doc = "GPIO input function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "GPIO input function configuration register"]
pub mod func_in_sel_cfg;
#[doc = "GPIO output function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "GPIO output function configuration register"]
pub mod func_out_sel_cfg;
#[doc = "GPIO clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "GPIO clock gate register"]
pub mod clock_gate;
#[doc = "GPIO version register\n\nRead-write, reset value `0x0250_8150`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "GPIO version register"]
pub mod date;
