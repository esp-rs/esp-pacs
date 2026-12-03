#[doc = "Register `RD_BLK2_DATA3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:9 - Store the bit \\[5:14\\] of pvt."]
    #[inline(always)]
    pub fn pvt_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:31 - Store the bit \\[0:21\\] of ADC calibration data."]
    #[inline(always)]
    pub fn adc_calibration_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 10) & 0x003f_ffff)
    }
}
#[doc = "`RD_BLK2_DATA3` register"]
pub struct RD_BLK2_DATA3_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK2_DATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
