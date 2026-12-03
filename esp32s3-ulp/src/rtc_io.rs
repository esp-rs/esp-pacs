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
    #[doc = "0x00 - RTC GPIO 0 ~ 21 output data register"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - one set RTC GPIO output data"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - one clear RTC GPIO output data"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Configure RTC GPIO output enable"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - one set RTC GPIO output enable"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - one clear RTC GPIO output enable"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RTC GPIO 0 ~ 21 interrupt status"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - One set RTC GPIO 0 ~ 21 interrupt status"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - One clear RTC GPIO 0 ~ 21 interrupt status"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RTC GPIO input data"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - configure RTC GPIO0"]
    #[inline(always)]
    pub const fn pin0(self) -> PIN0 {
        unsafe { <PIN0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure RTC GPIO1"]
    #[inline(always)]
    pub const fn pin1(self) -> PIN1 {
        unsafe { <PIN1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure RTC GPIO2"]
    #[inline(always)]
    pub const fn pin2(self) -> PIN2 {
        unsafe { <PIN2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - configure RTC GPIO3"]
    #[inline(always)]
    pub const fn pin3(self) -> PIN3 {
        unsafe { <PIN3>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - configure RTC GPIO4"]
    #[inline(always)]
    pub const fn pin4(self) -> PIN4 {
        unsafe { <PIN4>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure RTC GPIO5"]
    #[inline(always)]
    pub const fn pin5(self) -> PIN5 {
        unsafe { <PIN5>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - configure RTC GPIO6"]
    #[inline(always)]
    pub const fn pin6(self) -> PIN6 {
        unsafe { <PIN6>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - configure RTC GPIO7"]
    #[inline(always)]
    pub const fn pin7(self) -> PIN7 {
        unsafe { <PIN7>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - configure RTC GPIO8"]
    #[inline(always)]
    pub const fn pin8(self) -> PIN8 {
        unsafe { <PIN8>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - configure RTC GPIO9"]
    #[inline(always)]
    pub const fn pin9(self) -> PIN9 {
        unsafe { <PIN9>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - configure RTC GPIO10"]
    #[inline(always)]
    pub const fn pin10(self) -> PIN10 {
        unsafe { <PIN10>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - configure RTC GPIO11"]
    #[inline(always)]
    pub const fn pin11(self) -> PIN11 {
        unsafe { <PIN11>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - configure RTC GPIO12"]
    #[inline(always)]
    pub const fn pin12(self) -> PIN12 {
        unsafe { <PIN12>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - configure RTC GPIO13"]
    #[inline(always)]
    pub const fn pin13(self) -> PIN13 {
        unsafe { <PIN13>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - configure RTC GPIO14"]
    #[inline(always)]
    pub const fn pin14(self) -> PIN14 {
        unsafe { <PIN14>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - configure RTC GPIO15"]
    #[inline(always)]
    pub const fn pin15(self) -> PIN15 {
        unsafe { <PIN15>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - configure RTC GPIO16"]
    #[inline(always)]
    pub const fn pin16(self) -> PIN16 {
        unsafe { <PIN16>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - configure RTC GPIO17"]
    #[inline(always)]
    pub const fn pin17(self) -> PIN17 {
        unsafe { <PIN17>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - configure RTC GPIO18"]
    #[inline(always)]
    pub const fn pin18(self) -> PIN18 {
        unsafe { <PIN18>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - configure RTC GPIO19"]
    #[inline(always)]
    pub const fn pin19(self) -> PIN19 {
        unsafe { <PIN19>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - configure RTC GPIO20"]
    #[inline(always)]
    pub const fn pin20(self) -> PIN20 {
        unsafe { <PIN20>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - configure RTC GPIO21"]
    #[inline(always)]
    pub const fn pin21(self) -> PIN21 {
        unsafe { <PIN21>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - configure rtc debug"]
    #[inline(always)]
    pub const fn rtc_debug_sel(self) -> RTC_DEBUG_SEL {
        unsafe { <RTC_DEBUG_SEL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - configure RTC PAD0"]
    #[inline(always)]
    pub const fn touch_pad0(self) -> TOUCH_PAD0 {
        unsafe { <TOUCH_PAD0>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - configure RTC PAD1"]
    #[inline(always)]
    pub const fn touch_pad1(self) -> TOUCH_PAD1 {
        unsafe { <TOUCH_PAD1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - configure RTC PAD2"]
    #[inline(always)]
    pub const fn touch_pad2(self) -> TOUCH_PAD2 {
        unsafe { <TOUCH_PAD2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - configure RTC PAD3"]
    #[inline(always)]
    pub const fn touch_pad3(self) -> TOUCH_PAD3 {
        unsafe { <TOUCH_PAD3>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - configure RTC PAD4"]
    #[inline(always)]
    pub const fn touch_pad4(self) -> TOUCH_PAD4 {
        unsafe { <TOUCH_PAD4>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - configure RTC PAD5"]
    #[inline(always)]
    pub const fn touch_pad5(self) -> TOUCH_PAD5 {
        unsafe { <TOUCH_PAD5>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - configure RTC PAD6"]
    #[inline(always)]
    pub const fn touch_pad6(self) -> TOUCH_PAD6 {
        unsafe { <TOUCH_PAD6>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - configure RTC PAD7"]
    #[inline(always)]
    pub const fn touch_pad7(self) -> TOUCH_PAD7 {
        unsafe { <TOUCH_PAD7>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - configure RTC PAD8"]
    #[inline(always)]
    pub const fn touch_pad8(self) -> TOUCH_PAD8 {
        unsafe { <TOUCH_PAD8>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - configure RTC PAD9"]
    #[inline(always)]
    pub const fn touch_pad9(self) -> TOUCH_PAD9 {
        unsafe { <TOUCH_PAD9>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - configure RTC PAD10"]
    #[inline(always)]
    pub const fn touch_pad10(self) -> TOUCH_PAD10 {
        unsafe { <TOUCH_PAD10>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - configure RTC PAD11"]
    #[inline(always)]
    pub const fn touch_pad11(self) -> TOUCH_PAD11 {
        unsafe { <TOUCH_PAD11>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - configure RTC PAD12"]
    #[inline(always)]
    pub const fn touch_pad12(self) -> TOUCH_PAD12 {
        unsafe { <TOUCH_PAD12>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - configure RTC PAD13"]
    #[inline(always)]
    pub const fn touch_pad13(self) -> TOUCH_PAD13 {
        unsafe { <TOUCH_PAD13>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - configure RTC PAD14"]
    #[inline(always)]
    pub const fn touch_pad14(self) -> TOUCH_PAD14 {
        unsafe { <TOUCH_PAD14>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - configure RTC PAD15"]
    #[inline(always)]
    pub const fn xtal_32p_pad(self) -> XTAL_32P_PAD {
        unsafe { <XTAL_32P_PAD>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - configure RTC PAD16"]
    #[inline(always)]
    pub const fn xtal_32n_pad(self) -> XTAL_32N_PAD {
        unsafe { <XTAL_32N_PAD>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - configure RTC PAD17"]
    #[inline(always)]
    pub const fn pad_dac1(self) -> PAD_DAC1 {
        unsafe { <PAD_DAC1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - configure RTC PAD18"]
    #[inline(always)]
    pub const fn pad_dac2(self) -> PAD_DAC2 {
        unsafe { <PAD_DAC2>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - configure RTC PAD19"]
    #[inline(always)]
    pub const fn rtc_pad19(self) -> RTC_PAD19 {
        unsafe { <RTC_PAD19>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - configure RTC PAD20"]
    #[inline(always)]
    pub const fn rtc_pad20(self) -> RTC_PAD20 {
        unsafe { <RTC_PAD20>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - configure RTC PAD21"]
    #[inline(always)]
    pub const fn rtc_pad21(self) -> RTC_PAD21 {
        unsafe { <RTC_PAD21>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - configure EXT0 wakeup"]
    #[inline(always)]
    pub const fn ext_wakeup0(self) -> EXT_WAKEUP0 {
        unsafe { <EXT_WAKEUP0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - configure gpio pd XTAL"]
    #[inline(always)]
    pub const fn xtl_ext_ctr(self) -> XTL_EXT_CTR {
        unsafe { <XTL_EXT_CTR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - configure rtc i2c mux"]
    #[inline(always)]
    pub const fn sar_i2c_io(self) -> SAR_I2C_IO {
        unsafe { <SAR_I2C_IO>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - configure touch pad bufmode"]
    #[inline(always)]
    pub const fn touch_ctrl(self) -> TOUCH_CTRL {
        unsafe { <TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0x1fc - version"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "RTC GPIO 0 ~ 21 output data register\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "RTC GPIO 0 ~ 21 output data register"]
pub mod out;
#[doc = "one set RTC GPIO output data\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "one set RTC GPIO output data"]
pub mod out_w1ts;
#[doc = "one clear RTC GPIO output data\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "one clear RTC GPIO output data"]
pub mod out_w1tc;
#[doc = "Configure RTC GPIO output enable\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "Configure RTC GPIO output enable"]
pub mod enable;
#[doc = "one set RTC GPIO output enable\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "one set RTC GPIO output enable"]
pub mod enable_w1ts;
#[doc = "one clear RTC GPIO output enable\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "one clear RTC GPIO output enable"]
pub mod enable_w1tc;
#[doc = "RTC GPIO 0 ~ 21 interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "RTC GPIO 0 ~ 21 interrupt status"]
pub mod status;
#[doc = "One set RTC GPIO 0 ~ 21 interrupt status\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "One set RTC GPIO 0 ~ 21 interrupt status"]
pub mod status_w1ts;
#[doc = "One clear RTC GPIO 0 ~ 21 interrupt status\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "One clear RTC GPIO 0 ~ 21 interrupt status"]
pub mod status_w1tc;
#[doc = "RTC GPIO input data\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "RTC GPIO input data"]
pub mod in_;
#[doc = "configure RTC GPIO0\n\nRead-write, reset value `0`. Fields: [`R`](pin0::R), [`W`](pin0::W)."]
pub type PIN0 = crate::Reg<pin0::PIN0_SPEC>;
#[doc = "configure RTC GPIO0"]
pub mod pin0;
#[doc = "configure RTC GPIO1\n\nRead-write, reset value `0`. Fields: [`R`](pin1::R), [`W`](pin1::W)."]
pub type PIN1 = crate::Reg<pin1::PIN1_SPEC>;
#[doc = "configure RTC GPIO1"]
pub mod pin1;
#[doc = "configure RTC GPIO2\n\nRead-write, reset value `0`. Fields: [`R`](pin2::R), [`W`](pin2::W)."]
pub type PIN2 = crate::Reg<pin2::PIN2_SPEC>;
#[doc = "configure RTC GPIO2"]
pub mod pin2;
#[doc = "configure RTC GPIO3\n\nRead-write, reset value `0`. Fields: [`R`](pin3::R), [`W`](pin3::W)."]
pub type PIN3 = crate::Reg<pin3::PIN3_SPEC>;
#[doc = "configure RTC GPIO3"]
pub mod pin3;
#[doc = "configure RTC GPIO4\n\nRead-write, reset value `0`. Fields: [`R`](pin4::R), [`W`](pin4::W)."]
pub type PIN4 = crate::Reg<pin4::PIN4_SPEC>;
#[doc = "configure RTC GPIO4"]
pub mod pin4;
#[doc = "configure RTC GPIO5\n\nRead-write, reset value `0`. Fields: [`R`](pin5::R), [`W`](pin5::W)."]
pub type PIN5 = crate::Reg<pin5::PIN5_SPEC>;
#[doc = "configure RTC GPIO5"]
pub mod pin5;
#[doc = "configure RTC GPIO6\n\nRead-write, reset value `0`. Fields: [`R`](pin6::R), [`W`](pin6::W)."]
pub type PIN6 = crate::Reg<pin6::PIN6_SPEC>;
#[doc = "configure RTC GPIO6"]
pub mod pin6;
#[doc = "configure RTC GPIO7\n\nRead-write, reset value `0`. Fields: [`R`](pin7::R), [`W`](pin7::W)."]
pub type PIN7 = crate::Reg<pin7::PIN7_SPEC>;
#[doc = "configure RTC GPIO7"]
pub mod pin7;
#[doc = "configure RTC GPIO8\n\nRead-write, reset value `0`. Fields: [`R`](pin8::R), [`W`](pin8::W)."]
pub type PIN8 = crate::Reg<pin8::PIN8_SPEC>;
#[doc = "configure RTC GPIO8"]
pub mod pin8;
#[doc = "configure RTC GPIO9\n\nRead-write, reset value `0`. Fields: [`R`](pin9::R), [`W`](pin9::W)."]
pub type PIN9 = crate::Reg<pin9::PIN9_SPEC>;
#[doc = "configure RTC GPIO9"]
pub mod pin9;
#[doc = "configure RTC GPIO10\n\nRead-write, reset value `0`. Fields: [`R`](pin10::R), [`W`](pin10::W)."]
pub type PIN10 = crate::Reg<pin10::PIN10_SPEC>;
#[doc = "configure RTC GPIO10"]
pub mod pin10;
#[doc = "configure RTC GPIO11\n\nRead-write, reset value `0`. Fields: [`R`](pin11::R), [`W`](pin11::W)."]
pub type PIN11 = crate::Reg<pin11::PIN11_SPEC>;
#[doc = "configure RTC GPIO11"]
pub mod pin11;
#[doc = "configure RTC GPIO12\n\nRead-write, reset value `0`. Fields: [`R`](pin12::R), [`W`](pin12::W)."]
pub type PIN12 = crate::Reg<pin12::PIN12_SPEC>;
#[doc = "configure RTC GPIO12"]
pub mod pin12;
#[doc = "configure RTC GPIO13\n\nRead-write, reset value `0`. Fields: [`R`](pin13::R), [`W`](pin13::W)."]
pub type PIN13 = crate::Reg<pin13::PIN13_SPEC>;
#[doc = "configure RTC GPIO13"]
pub mod pin13;
#[doc = "configure RTC GPIO14\n\nRead-write, reset value `0`. Fields: [`R`](pin14::R), [`W`](pin14::W)."]
pub type PIN14 = crate::Reg<pin14::PIN14_SPEC>;
#[doc = "configure RTC GPIO14"]
pub mod pin14;
#[doc = "configure RTC GPIO15\n\nRead-write, reset value `0`. Fields: [`R`](pin15::R), [`W`](pin15::W)."]
pub type PIN15 = crate::Reg<pin15::PIN15_SPEC>;
#[doc = "configure RTC GPIO15"]
pub mod pin15;
#[doc = "configure RTC GPIO16\n\nRead-write, reset value `0`. Fields: [`R`](pin16::R), [`W`](pin16::W)."]
pub type PIN16 = crate::Reg<pin16::PIN16_SPEC>;
#[doc = "configure RTC GPIO16"]
pub mod pin16;
#[doc = "configure RTC GPIO17\n\nRead-write, reset value `0`. Fields: [`R`](pin17::R), [`W`](pin17::W)."]
pub type PIN17 = crate::Reg<pin17::PIN17_SPEC>;
#[doc = "configure RTC GPIO17"]
pub mod pin17;
#[doc = "configure RTC GPIO18\n\nRead-write, reset value `0`. Fields: [`R`](pin18::R), [`W`](pin18::W)."]
pub type PIN18 = crate::Reg<pin18::PIN18_SPEC>;
#[doc = "configure RTC GPIO18"]
pub mod pin18;
#[doc = "configure RTC GPIO19\n\nRead-write, reset value `0`. Fields: [`R`](pin19::R), [`W`](pin19::W)."]
pub type PIN19 = crate::Reg<pin19::PIN19_SPEC>;
#[doc = "configure RTC GPIO19"]
pub mod pin19;
#[doc = "configure RTC GPIO20\n\nRead-write, reset value `0`. Fields: [`R`](pin20::R), [`W`](pin20::W)."]
pub type PIN20 = crate::Reg<pin20::PIN20_SPEC>;
#[doc = "configure RTC GPIO20"]
pub mod pin20;
#[doc = "configure RTC GPIO21\n\nRead-write, reset value `0`. Fields: [`R`](pin21::R), [`W`](pin21::W)."]
pub type PIN21 = crate::Reg<pin21::PIN21_SPEC>;
#[doc = "configure RTC GPIO21"]
pub mod pin21;
#[doc = "configure rtc debug\n\nRead-write, reset value `0`. Fields: [`R`](rtc_debug_sel::R), [`W`](rtc_debug_sel::W)."]
pub type RTC_DEBUG_SEL = crate::Reg<rtc_debug_sel::RTC_DEBUG_SEL_SPEC>;
#[doc = "configure rtc debug"]
pub mod rtc_debug_sel;
#[doc = "configure RTC PAD0\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_pad0::R), [`W`](touch_pad0::W)."]
pub type TOUCH_PAD0 = crate::Reg<touch_pad0::TOUCH_PAD0_SPEC>;
#[doc = "configure RTC PAD0"]
pub mod touch_pad0;
#[doc = "configure RTC PAD1\n\nRead-write, reset value `0x4800_0000`. Fields: [`R`](touch_pad1::R), [`W`](touch_pad1::W)."]
pub type TOUCH_PAD1 = crate::Reg<touch_pad1::TOUCH_PAD1_SPEC>;
#[doc = "configure RTC PAD1"]
pub mod touch_pad1;
#[doc = "configure RTC PAD2\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_pad2::R), [`W`](touch_pad2::W)."]
pub type TOUCH_PAD2 = crate::Reg<touch_pad2::TOUCH_PAD2_SPEC>;
#[doc = "configure RTC PAD2"]
pub mod touch_pad2;
#[doc = "configure RTC PAD3\n\nRead-write, reset value `0x4800_0000`. Fields: [`R`](touch_pad3::R), [`W`](touch_pad3::W)."]
pub type TOUCH_PAD3 = crate::Reg<touch_pad3::TOUCH_PAD3_SPEC>;
#[doc = "configure RTC PAD3"]
pub mod touch_pad3;
#[doc = "configure RTC PAD4\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_pad4::R), [`W`](touch_pad4::W)."]
pub type TOUCH_PAD4 = crate::Reg<touch_pad4::TOUCH_PAD4_SPEC>;
#[doc = "configure RTC PAD4"]
pub mod touch_pad4;
#[doc = "configure RTC PAD5\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_pad5::R), [`W`](touch_pad5::W)."]
pub type TOUCH_PAD5 = crate::Reg<touch_pad5::TOUCH_PAD5_SPEC>;
#[doc = "configure RTC PAD5"]
pub mod touch_pad5;
#[doc = "configure RTC PAD6\n\nRead-write, reset value `0x4800_0000`. Fields: [`R`](touch_pad6::R), [`W`](touch_pad6::W)."]
pub type TOUCH_PAD6 = crate::Reg<touch_pad6::TOUCH_PAD6_SPEC>;
#[doc = "configure RTC PAD6"]
pub mod touch_pad6;
#[doc = "configure RTC PAD7\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad7::R), [`W`](touch_pad7::W)."]
pub type TOUCH_PAD7 = crate::Reg<touch_pad7::TOUCH_PAD7_SPEC>;
#[doc = "configure RTC PAD7"]
pub mod touch_pad7;
#[doc = "configure RTC PAD8\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad8::R), [`W`](touch_pad8::W)."]
pub type TOUCH_PAD8 = crate::Reg<touch_pad8::TOUCH_PAD8_SPEC>;
#[doc = "configure RTC PAD8"]
pub mod touch_pad8;
#[doc = "configure RTC PAD9\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad9::R), [`W`](touch_pad9::W)."]
pub type TOUCH_PAD9 = crate::Reg<touch_pad9::TOUCH_PAD9_SPEC>;
#[doc = "configure RTC PAD9"]
pub mod touch_pad9;
#[doc = "configure RTC PAD10\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad10::R), [`W`](touch_pad10::W)."]
pub type TOUCH_PAD10 = crate::Reg<touch_pad10::TOUCH_PAD10_SPEC>;
#[doc = "configure RTC PAD10"]
pub mod touch_pad10;
#[doc = "configure RTC PAD11\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad11::R), [`W`](touch_pad11::W)."]
pub type TOUCH_PAD11 = crate::Reg<touch_pad11::TOUCH_PAD11_SPEC>;
#[doc = "configure RTC PAD11"]
pub mod touch_pad11;
#[doc = "configure RTC PAD12\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad12::R), [`W`](touch_pad12::W)."]
pub type TOUCH_PAD12 = crate::Reg<touch_pad12::TOUCH_PAD12_SPEC>;
#[doc = "configure RTC PAD12"]
pub mod touch_pad12;
#[doc = "configure RTC PAD13\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad13::R), [`W`](touch_pad13::W)."]
pub type TOUCH_PAD13 = crate::Reg<touch_pad13::TOUCH_PAD13_SPEC>;
#[doc = "configure RTC PAD13"]
pub mod touch_pad13;
#[doc = "configure RTC PAD14\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_pad14::R), [`W`](touch_pad14::W)."]
pub type TOUCH_PAD14 = crate::Reg<touch_pad14::TOUCH_PAD14_SPEC>;
#[doc = "configure RTC PAD14"]
pub mod touch_pad14;
#[doc = "configure RTC PAD15\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](xtal_32p_pad::R), [`W`](xtal_32p_pad::W)."]
pub type XTAL_32P_PAD = crate::Reg<xtal_32p_pad::XTAL_32P_PAD_SPEC>;
#[doc = "configure RTC PAD15"]
pub mod xtal_32p_pad;
#[doc = "configure RTC PAD16\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](xtal_32n_pad::R), [`W`](xtal_32n_pad::W)."]
pub type XTAL_32N_PAD = crate::Reg<xtal_32n_pad::XTAL_32N_PAD_SPEC>;
#[doc = "configure RTC PAD16"]
pub mod xtal_32n_pad;
#[doc = "configure RTC PAD17\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](pad_dac1::R), [`W`](pad_dac1::W)."]
pub type PAD_DAC1 = crate::Reg<pad_dac1::PAD_DAC1_SPEC>;
#[doc = "configure RTC PAD17"]
pub mod pad_dac1;
#[doc = "configure RTC PAD18\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](pad_dac2::R), [`W`](pad_dac2::W)."]
pub type PAD_DAC2 = crate::Reg<pad_dac2::PAD_DAC2_SPEC>;
#[doc = "configure RTC PAD18"]
pub mod pad_dac2;
#[doc = "configure RTC PAD19\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad19::R), [`W`](rtc_pad19::W)."]
pub type RTC_PAD19 = crate::Reg<rtc_pad19::RTC_PAD19_SPEC>;
#[doc = "configure RTC PAD19"]
pub mod rtc_pad19;
#[doc = "configure RTC PAD20\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad20::R), [`W`](rtc_pad20::W)."]
pub type RTC_PAD20 = crate::Reg<rtc_pad20::RTC_PAD20_SPEC>;
#[doc = "configure RTC PAD20"]
pub mod rtc_pad20;
#[doc = "configure RTC PAD21\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad21::R), [`W`](rtc_pad21::W)."]
pub type RTC_PAD21 = crate::Reg<rtc_pad21::RTC_PAD21_SPEC>;
#[doc = "configure RTC PAD21"]
pub mod rtc_pad21;
#[doc = "configure EXT0 wakeup\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup0::R), [`W`](ext_wakeup0::W)."]
pub type EXT_WAKEUP0 = crate::Reg<ext_wakeup0::EXT_WAKEUP0_SPEC>;
#[doc = "configure EXT0 wakeup"]
pub mod ext_wakeup0;
#[doc = "configure gpio pd XTAL\n\nRead-write, reset value `0`. Fields: [`R`](xtl_ext_ctr::R), [`W`](xtl_ext_ctr::W)."]
pub type XTL_EXT_CTR = crate::Reg<xtl_ext_ctr::XTL_EXT_CTR_SPEC>;
#[doc = "configure gpio pd XTAL"]
pub mod xtl_ext_ctr;
#[doc = "configure rtc i2c mux\n\nRead-write, reset value `0`. Fields: [`R`](sar_i2c_io::R), [`W`](sar_i2c_io::W)."]
pub type SAR_I2C_IO = crate::Reg<sar_i2c_io::SAR_I2C_IO_SPEC>;
#[doc = "configure rtc i2c mux"]
pub mod sar_i2c_io;
#[doc = "configure touch pad bufmode\n\nRead-write, reset value `0`. Fields: [`R`](touch_ctrl::R), [`W`](touch_ctrl::W)."]
pub type TOUCH_CTRL = crate::Reg<touch_ctrl::TOUCH_CTRL_SPEC>;
#[doc = "configure touch pad bufmode"]
pub mod touch_ctrl;
#[doc = "version\n\nRead-write, reset value `0x0210_1180`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "version"]
pub mod date;
