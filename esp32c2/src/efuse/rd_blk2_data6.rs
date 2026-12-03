#[doc = "Register `RD_BLK2_DATA6` reader"]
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
    #[doc = "Bits 0:10 - Store the bit \\[86:96\\] of ADC calibration data."]
    #[inline(always)]
    pub fn adc_calibration_3(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:31 - Store the bit \\[0:20\\] of block2 reserved data."]
    #[inline(always)]
    pub fn blk2_reserved_data_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 11) & 0x001f_ffff)
    }
}
#[doc = "`RD_BLK2_DATA6` register"]
pub struct RD_BLK2_DATA6_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK2_DATA6_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
