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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28..0x70 - "]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 18][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(40 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x70 - "]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 4, 18) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn rtc_debug_sel(self) -> RTC_DEBUG_SEL {
        unsafe { <RTC_DEBUG_SEL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn dig_pad_hold(self) -> DIG_PAD_HOLD {
        unsafe { <DIG_PAD_HOLD>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn hall_sens(self) -> HALL_SENS {
        unsafe { <HALL_SENS>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn sensor_pads(self) -> SENSOR_PADS {
        unsafe { <SENSOR_PADS>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn adc_pad(self) -> ADC_PAD {
        unsafe { <ADC_PAD>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84..0x8c - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `PAD_DAC1` register.</div>"]
    #[inline(always)]
    pub const fn pad_dac(self, n: usize) -> PAD_DAC {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <PAD_DAC>::from_ptr(self.ptr.wrapping_add(132 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x84..0x8c - "]
    #[inline(always)]
    pub fn pad_dac_iter(self) -> crate::ArrayIter<PAD_DAC> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(132), 4, 2) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn xtal_32k_pad(self) -> XTAL_32K_PAD {
        unsafe { <XTAL_32K_PAD>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn touch_cfg(self) -> TOUCH_CFG {
        unsafe { <TOUCH_CFG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn touch_pad0(self) -> TOUCH_PAD0 {
        unsafe { <TOUCH_PAD0>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn touch_pad1(self) -> TOUCH_PAD1 {
        unsafe { <TOUCH_PAD1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn touch_pad2(self) -> TOUCH_PAD2 {
        unsafe { <TOUCH_PAD2>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn touch_pad3(self) -> TOUCH_PAD3 {
        unsafe { <TOUCH_PAD3>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn touch_pad4(self) -> TOUCH_PAD4 {
        unsafe { <TOUCH_PAD4>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn touch_pad5(self) -> TOUCH_PAD5 {
        unsafe { <TOUCH_PAD5>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn touch_pad6(self) -> TOUCH_PAD6 {
        unsafe { <TOUCH_PAD6>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn touch_pad7(self) -> TOUCH_PAD7 {
        unsafe { <TOUCH_PAD7>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn touch_pad8(self) -> TOUCH_PAD8 {
        unsafe { <TOUCH_PAD8>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn touch_pad9(self) -> TOUCH_PAD9 {
        unsafe { <TOUCH_PAD9>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn ext_wakeup0(self) -> EXT_WAKEUP0 {
        unsafe { <EXT_WAKEUP0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn xtl_ext_ctr(self) -> XTL_EXT_CTR {
        unsafe { <XTL_EXT_CTR>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn sar_i2c_io(self) -> SAR_I2C_IO {
        unsafe { <SAR_I2C_IO>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = ""]
pub mod out;
#[doc = "Write-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = ""]
pub mod out_w1ts;
#[doc = "Write-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = ""]
pub mod out_w1tc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = ""]
pub mod enable;
#[doc = "Write-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = ""]
pub mod enable_w1ts;
#[doc = "Write-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = ""]
pub mod enable_w1tc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = ""]
pub mod status;
#[doc = "Write-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = ""]
pub mod status_w1ts;
#[doc = "Write-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = ""]
pub mod status_w1tc;
#[doc = "Read-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = ""]
pub mod in_;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = ""]
pub mod pin;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rtc_debug_sel::R), [`W`](rtc_debug_sel::W)."]
pub type RTC_DEBUG_SEL = crate::Reg<rtc_debug_sel::RTC_DEBUG_SEL_SPEC>;
#[doc = ""]
pub mod rtc_debug_sel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dig_pad_hold::R), [`W`](dig_pad_hold::W)."]
pub type DIG_PAD_HOLD = crate::Reg<dig_pad_hold::DIG_PAD_HOLD_SPEC>;
#[doc = ""]
pub mod dig_pad_hold;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hall_sens::R), [`W`](hall_sens::W)."]
pub type HALL_SENS = crate::Reg<hall_sens::HALL_SENS_SPEC>;
#[doc = ""]
pub mod hall_sens;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sensor_pads::R), [`W`](sensor_pads::W)."]
pub type SENSOR_PADS = crate::Reg<sensor_pads::SENSOR_PADS_SPEC>;
#[doc = ""]
pub mod sensor_pads;
#[doc = "Read-write, reset value `0`. Fields: [`R`](adc_pad::R), [`W`](adc_pad::W)."]
pub type ADC_PAD = crate::Reg<adc_pad::ADC_PAD_SPEC>;
#[doc = ""]
pub mod adc_pad;
#[doc = "Read-write, reset value `0x8000_0000`. Fields: [`R`](pad_dac::R), [`W`](pad_dac::W)."]
pub type PAD_DAC = crate::Reg<pad_dac::PAD_DAC_SPEC>;
#[doc = ""]
pub mod pad_dac;
#[doc = "Read-write, reset value `0x8410_0010`. Fields: [`R`](xtal_32k_pad::R), [`W`](xtal_32k_pad::W)."]
pub type XTAL_32K_PAD = crate::Reg<xtal_32k_pad::XTAL_32K_PAD_SPEC>;
#[doc = ""]
pub mod xtal_32k_pad;
#[doc = "Read-write, reset value `0x6600_0000`. Fields: [`R`](touch_cfg::R), [`W`](touch_cfg::W)."]
pub type TOUCH_CFG = crate::Reg<touch_cfg::TOUCH_CFG_SPEC>;
#[doc = ""]
pub mod touch_cfg;
#[doc = "Read-write, reset value `0x5200_0000`. Fields: [`R`](touch_pad0::R), [`W`](touch_pad0::W)."]
pub type TOUCH_PAD0 = crate::Reg<touch_pad0::TOUCH_PAD0_SPEC>;
#[doc = ""]
pub mod touch_pad0;
pub use touch_pad0 as touch_pad1;
pub use touch_pad0 as touch_pad2;
pub use touch_pad0 as touch_pad3;
pub use touch_pad0 as touch_pad4;
pub use touch_pad0 as touch_pad5;
pub use touch_pad0 as touch_pad6;
pub use touch_pad0 as touch_pad7;
pub use TOUCH_PAD0 as TOUCH_PAD1;
pub use TOUCH_PAD0 as TOUCH_PAD2;
pub use TOUCH_PAD0 as TOUCH_PAD3;
pub use TOUCH_PAD0 as TOUCH_PAD4;
pub use TOUCH_PAD0 as TOUCH_PAD5;
pub use TOUCH_PAD0 as TOUCH_PAD6;
pub use TOUCH_PAD0 as TOUCH_PAD7;
#[doc = "Read-write, reset value `0x0200_0000`. Fields: [`R`](touch_pad8::R), [`W`](touch_pad8::W)."]
pub type TOUCH_PAD8 = crate::Reg<touch_pad8::TOUCH_PAD8_SPEC>;
#[doc = ""]
pub mod touch_pad8;
pub use touch_pad8 as touch_pad9;
pub use TOUCH_PAD8 as TOUCH_PAD9;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_wakeup0::R), [`W`](ext_wakeup0::W)."]
pub type EXT_WAKEUP0 = crate::Reg<ext_wakeup0::EXT_WAKEUP0_SPEC>;
#[doc = ""]
pub mod ext_wakeup0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xtl_ext_ctr::R), [`W`](xtl_ext_ctr::W)."]
pub type XTL_EXT_CTR = crate::Reg<xtl_ext_ctr::XTL_EXT_CTR_SPEC>;
#[doc = ""]
pub mod xtl_ext_ctr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_i2c_io::R), [`W`](sar_i2c_io::W)."]
pub type SAR_I2C_IO = crate::Reg<sar_i2c_io::SAR_I2C_IO_SPEC>;
#[doc = ""]
pub mod sar_i2c_io;
pub use crate::apb_ctrl::{date, DATE};
