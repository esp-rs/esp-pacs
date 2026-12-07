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
    #[doc = "0x00 - RTC GPIO output register"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RTC GPIO output bit set register"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RTC GPIO output bit clear register"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RTC GPIO output enable register"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RTC GPIO output enable bit set register"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RTC GPIO output enable bit clear register"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RTC GPIO interrupt status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RTC GPIO interrupt status bit set register"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RTC GPIO interrupt status bit clear register"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RTC GPIO input register"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28..0x80 - RTC configuration for pin %s"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 22][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(40 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x80 - RTC configuration for pin %s"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 4, 22) }
    }
    #[doc = "0x80 - RTC debug select register"]
    #[inline(always)]
    pub const fn rtc_debug_sel(self) -> RTC_DEBUG_SEL {
        unsafe { <RTC_DEBUG_SEL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84..0xc0 - Touch pad %s configuration register"]
    #[inline(always)]
    pub const fn touch_pad(self, n: usize) -> TOUCH_PAD {
        #[allow(clippy::no_effect)]
        [(); 15][n];
        unsafe { <TOUCH_PAD>::from_ptr(self.ptr.wrapping_add(132 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x84..0xc0 - Touch pad %s configuration register"]
    #[inline(always)]
    pub fn touch_pad_iter(self) -> crate::ArrayIter<TOUCH_PAD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(132), 4, 15) }
    }
    #[doc = "0xc0 - 32KHz crystal P-pad configuration register"]
    #[inline(always)]
    pub const fn xtal_32p_pad(self) -> XTAL_32P_PAD {
        unsafe { <XTAL_32P_PAD>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - 32KHz crystal N-pad configuration register"]
    #[inline(always)]
    pub const fn xtal_32n_pad(self) -> XTAL_32N_PAD {
        unsafe { <XTAL_32N_PAD>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - DAC1 configuration register"]
    #[inline(always)]
    pub const fn pad_dac1(self) -> PAD_DAC1 {
        unsafe { <PAD_DAC1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - DAC2 configuration register"]
    #[inline(always)]
    pub const fn pad_dac2(self) -> PAD_DAC2 {
        unsafe { <PAD_DAC2>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Touch pad 19 configuration register"]
    #[inline(always)]
    pub const fn rtc_pad19(self) -> RTC_PAD19 {
        unsafe { <RTC_PAD19>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Touch pad 20 configuration register"]
    #[inline(always)]
    pub const fn rtc_pad20(self) -> RTC_PAD20 {
        unsafe { <RTC_PAD20>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Touch pad 21 configuration register"]
    #[inline(always)]
    pub const fn rtc_pad21(self) -> RTC_PAD21 {
        unsafe { <RTC_PAD21>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - External wake up configuration register"]
    #[inline(always)]
    pub const fn ext_wakeup0(self) -> EXT_WAKEUP0 {
        unsafe { <EXT_WAKEUP0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - Crystal power down enable GPIO source"]
    #[inline(always)]
    pub const fn xtl_ext_ctr(self) -> XTL_EXT_CTR {
        unsafe { <XTL_EXT_CTR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - RTC I2C pad selection"]
    #[inline(always)]
    pub const fn sar_i2c_io(self) -> SAR_I2C_IO {
        unsafe { <SAR_I2C_IO>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Touch control register"]
    #[inline(always)]
    pub const fn rtc_io_touch_ctrl(self) -> RTC_IO_TOUCH_CTRL {
        unsafe { <RTC_IO_TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0x1fc - Version control register"]
    #[inline(always)]
    pub const fn rtc_io_date(self) -> RTC_IO_DATE {
        unsafe { <RTC_IO_DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "RTC GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "RTC GPIO output register"]
pub mod out;
#[doc = "RTC GPIO output bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "RTC GPIO output bit set register"]
pub mod out_w1ts;
#[doc = "RTC GPIO output bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "RTC GPIO output bit clear register"]
pub mod out_w1tc;
#[doc = "RTC GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "RTC GPIO output enable register"]
pub mod enable;
#[doc = "RTC GPIO output enable bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "RTC GPIO output enable bit set register"]
pub mod enable_w1ts;
#[doc = "RTC GPIO output enable bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "RTC GPIO output enable bit clear register"]
pub mod enable_w1tc;
#[doc = "RTC GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "RTC GPIO interrupt status register"]
pub mod status;
#[doc = "RTC GPIO interrupt status bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "RTC GPIO interrupt status bit set register"]
pub mod status_w1ts;
#[doc = "RTC GPIO interrupt status bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "RTC GPIO interrupt status bit clear register"]
pub mod status_w1tc;
#[doc = "RTC GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "RTC GPIO input register"]
pub mod in_;
#[doc = "RTC configuration for pin %s\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "RTC configuration for pin %s"]
pub mod pin;
#[doc = "RTC debug select register\n\nRead-write, reset value `0`. Fields: [`R`](rtc_debug_sel::R), [`W`](rtc_debug_sel::W)."]
pub type RTC_DEBUG_SEL = crate::Reg<rtc_debug_sel::RTC_DEBUG_SEL_SPEC>;
#[doc = "RTC debug select register"]
pub mod rtc_debug_sel;
#[doc = "Touch pad %s configuration register\n\nRead-write, reset value `0x5200_0000`. Fields: [`R`](touch_pad::R), [`W`](touch_pad::W)."]
pub type TOUCH_PAD = crate::Reg<touch_pad::TOUCH_PAD_SPEC>;
#[doc = "Touch pad %s configuration register"]
pub mod touch_pad;
#[doc = "32KHz crystal P-pad configuration register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](xtal_32p_pad::R), [`W`](xtal_32p_pad::W)."]
pub type XTAL_32P_PAD = crate::Reg<xtal_32p_pad::XTAL_32P_PAD_SPEC>;
#[doc = "32KHz crystal P-pad configuration register"]
pub mod xtal_32p_pad;
#[doc = "32KHz crystal N-pad configuration register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](xtal_32n_pad::R), [`W`](xtal_32n_pad::W)."]
pub type XTAL_32N_PAD = crate::Reg<xtal_32n_pad::XTAL_32N_PAD_SPEC>;
#[doc = "32KHz crystal N-pad configuration register"]
pub mod xtal_32n_pad;
#[doc = "DAC1 configuration register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](pad_dac1::R), [`W`](pad_dac1::W)."]
pub type PAD_DAC1 = crate::Reg<pad_dac1::PAD_DAC1_SPEC>;
#[doc = "DAC1 configuration register"]
pub mod pad_dac1;
#[doc = "DAC2 configuration register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](pad_dac2::R), [`W`](pad_dac2::W)."]
pub type PAD_DAC2 = crate::Reg<pad_dac2::PAD_DAC2_SPEC>;
#[doc = "DAC2 configuration register"]
pub mod pad_dac2;
#[doc = "Touch pad 19 configuration register\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad19::R), [`W`](rtc_pad19::W)."]
pub type RTC_PAD19 = crate::Reg<rtc_pad19::RTC_PAD19_SPEC>;
#[doc = "Touch pad 19 configuration register"]
pub mod rtc_pad19;
#[doc = "Touch pad 20 configuration register\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad20::R), [`W`](rtc_pad20::W)."]
pub type RTC_PAD20 = crate::Reg<rtc_pad20::RTC_PAD20_SPEC>;
#[doc = "Touch pad 20 configuration register"]
pub mod rtc_pad20;
#[doc = "Touch pad 21 configuration register\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad21::R), [`W`](rtc_pad21::W)."]
pub type RTC_PAD21 = crate::Reg<rtc_pad21::RTC_PAD21_SPEC>;
#[doc = "Touch pad 21 configuration register"]
pub mod rtc_pad21;
#[doc = "External wake up configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup0::R), [`W`](ext_wakeup0::W)."]
pub type EXT_WAKEUP0 = crate::Reg<ext_wakeup0::EXT_WAKEUP0_SPEC>;
#[doc = "External wake up configuration register"]
pub mod ext_wakeup0;
#[doc = "Crystal power down enable GPIO source\n\nRead-write, reset value `0`. Fields: [`R`](xtl_ext_ctr::R), [`W`](xtl_ext_ctr::W)."]
pub type XTL_EXT_CTR = crate::Reg<xtl_ext_ctr::XTL_EXT_CTR_SPEC>;
#[doc = "Crystal power down enable GPIO source"]
pub mod xtl_ext_ctr;
#[doc = "RTC I2C pad selection\n\nRead-write, reset value `0`. Fields: [`R`](sar_i2c_io::R), [`W`](sar_i2c_io::W)."]
pub type SAR_I2C_IO = crate::Reg<sar_i2c_io::SAR_I2C_IO_SPEC>;
#[doc = "RTC I2C pad selection"]
pub mod sar_i2c_io;
#[doc = "Touch control register\n\nRead-write, reset value `0`. Fields: [`R`](rtc_io_touch_ctrl::R), [`W`](rtc_io_touch_ctrl::W)."]
pub type RTC_IO_TOUCH_CTRL = crate::Reg<rtc_io_touch_ctrl::RTC_IO_TOUCH_CTRL_SPEC>;
#[doc = "Touch control register"]
pub mod rtc_io_touch_ctrl;
#[doc = "Version control register\n\nRead-write, reset value `0x0190_3170`. Fields: [`R`](rtc_io_date::R), [`W`](rtc_io_date::W)."]
pub type RTC_IO_DATE = crate::Reg<rtc_io_date::RTC_IO_DATE_SPEC>;
#[doc = "Version control register"]
pub mod rtc_io_date;
