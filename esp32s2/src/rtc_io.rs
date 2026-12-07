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
    pub const fn rtc_gpio_out(self) -> RTC_GPIO_OUT {
        unsafe { <RTC_GPIO_OUT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RTC GPIO output bit set register"]
    #[inline(always)]
    pub const fn rtc_gpio_out_w1ts(self) -> RTC_GPIO_OUT_W1TS {
        unsafe { <RTC_GPIO_OUT_W1TS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RTC GPIO output bit clear register"]
    #[inline(always)]
    pub const fn rtc_gpio_out_w1tc(self) -> RTC_GPIO_OUT_W1TC {
        unsafe { <RTC_GPIO_OUT_W1TC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RTC GPIO output enable register"]
    #[inline(always)]
    pub const fn rtc_gpio_enable(self) -> RTC_GPIO_ENABLE {
        unsafe { <RTC_GPIO_ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RTC GPIO output enable bit set register"]
    #[inline(always)]
    pub const fn rtc_gpio_enable_w1ts(self) -> RTC_GPIO_ENABLE_W1TS {
        unsafe { <RTC_GPIO_ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RTC GPIO output enable bit clear register"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RTC GPIO interrupt status register"]
    #[inline(always)]
    pub const fn rtc_gpio_status(self) -> RTC_GPIO_STATUS {
        unsafe { <RTC_GPIO_STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RTC GPIO interrupt status bit set register"]
    #[inline(always)]
    pub const fn rtc_gpio_status_w1ts(self) -> RTC_GPIO_STATUS_W1TS {
        unsafe { <RTC_GPIO_STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RTC GPIO interrupt status bit clear register"]
    #[inline(always)]
    pub const fn rtc_gpio_status_w1tc(self) -> RTC_GPIO_STATUS_W1TC {
        unsafe { <RTC_GPIO_STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RTC GPIO input register"]
    #[inline(always)]
    pub const fn rtc_gpio_in(self) -> RTC_GPIO_IN {
        unsafe { <RTC_GPIO_IN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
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
    #[doc = "0xc8..0xd0 - DAC%s configuration register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `PAD_DAC1` register.</div>"]
    #[inline(always)]
    pub const fn pad_dac(self, n: usize) -> PAD_DAC {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <PAD_DAC>::from_ptr(self.ptr.wrapping_add(200 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xc8..0xd0 - DAC%s configuration register"]
    #[inline(always)]
    pub fn pad_dac_iter(self) -> crate::ArrayIter<PAD_DAC> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(200), 4, 2) }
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
#[doc = "RTC GPIO output register\n\nRead-write, reset value `0`. Fields: [`R`](rtc_gpio_out::R), [`W`](rtc_gpio_out::W)."]
pub type RTC_GPIO_OUT = crate::Reg<rtc_gpio_out::RTC_GPIO_OUT_SPEC>;
#[doc = "RTC GPIO output register"]
pub mod rtc_gpio_out;
#[doc = "RTC GPIO output bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](rtc_gpio_out_w1ts::W)."]
pub type RTC_GPIO_OUT_W1TS = crate::Reg<rtc_gpio_out_w1ts::RTC_GPIO_OUT_W1TS_SPEC>;
#[doc = "RTC GPIO output bit set register"]
pub mod rtc_gpio_out_w1ts;
#[doc = "RTC GPIO output bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](rtc_gpio_out_w1tc::W)."]
pub type RTC_GPIO_OUT_W1TC = crate::Reg<rtc_gpio_out_w1tc::RTC_GPIO_OUT_W1TC_SPEC>;
#[doc = "RTC GPIO output bit clear register"]
pub mod rtc_gpio_out_w1tc;
#[doc = "RTC GPIO output enable register\n\nRead-write, reset value `0`. Fields: [`R`](rtc_gpio_enable::R), [`W`](rtc_gpio_enable::W)."]
pub type RTC_GPIO_ENABLE = crate::Reg<rtc_gpio_enable::RTC_GPIO_ENABLE_SPEC>;
#[doc = "RTC GPIO output enable register"]
pub mod rtc_gpio_enable;
#[doc = "RTC GPIO output enable bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](rtc_gpio_enable_w1ts::W)."]
pub type RTC_GPIO_ENABLE_W1TS = crate::Reg<rtc_gpio_enable_w1ts::RTC_GPIO_ENABLE_W1TS_SPEC>;
#[doc = "RTC GPIO output enable bit set register"]
pub mod rtc_gpio_enable_w1ts;
#[doc = "RTC GPIO output enable bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "RTC GPIO output enable bit clear register"]
pub mod enable_w1tc;
#[doc = "RTC GPIO interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](rtc_gpio_status::R), [`W`](rtc_gpio_status::W)."]
pub type RTC_GPIO_STATUS = crate::Reg<rtc_gpio_status::RTC_GPIO_STATUS_SPEC>;
#[doc = "RTC GPIO interrupt status register"]
pub mod rtc_gpio_status;
#[doc = "RTC GPIO interrupt status bit set register\n\nWrite-only, reset value `0`. Fields: [`W`](rtc_gpio_status_w1ts::W)."]
pub type RTC_GPIO_STATUS_W1TS = crate::Reg<rtc_gpio_status_w1ts::RTC_GPIO_STATUS_W1TS_SPEC>;
#[doc = "RTC GPIO interrupt status bit set register"]
pub mod rtc_gpio_status_w1ts;
#[doc = "RTC GPIO interrupt status bit clear register\n\nWrite-only, reset value `0`. Fields: [`W`](rtc_gpio_status_w1tc::W)."]
pub type RTC_GPIO_STATUS_W1TC = crate::Reg<rtc_gpio_status_w1tc::RTC_GPIO_STATUS_W1TC_SPEC>;
#[doc = "RTC GPIO interrupt status bit clear register"]
pub mod rtc_gpio_status_w1tc;
#[doc = "RTC GPIO input register\n\nRead-only, reset value `0`. Fields: [`R`](rtc_gpio_in::R)."]
pub type RTC_GPIO_IN = crate::Reg<rtc_gpio_in::RTC_GPIO_IN_SPEC>;
#[doc = "RTC GPIO input register"]
pub mod rtc_gpio_in;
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
pub use rtc_pad19 as xtal_32p_pad;
pub use rtc_pad19 as xtal_32n_pad;
pub use RTC_PAD19 as XTAL_32P_PAD;
pub use RTC_PAD19 as XTAL_32N_PAD;
#[doc = "DAC%s configuration register\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](pad_dac::R), [`W`](pad_dac::W)."]
pub type PAD_DAC = crate::Reg<pad_dac::PAD_DAC_SPEC>;
#[doc = "DAC%s configuration register"]
pub mod pad_dac;
#[doc = "Touch pad 19 configuration register\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](rtc_pad19::R), [`W`](rtc_pad19::W)."]
pub type RTC_PAD19 = crate::Reg<rtc_pad19::RTC_PAD19_SPEC>;
#[doc = "Touch pad 19 configuration register"]
pub mod rtc_pad19;
pub use rtc_pad19 as rtc_pad20;
pub use rtc_pad19 as rtc_pad21;
pub use RTC_PAD19 as RTC_PAD20;
pub use RTC_PAD19 as RTC_PAD21;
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
pub use crate::aes::{date as rtc_io_date, DATE as RTC_IO_DATE};
