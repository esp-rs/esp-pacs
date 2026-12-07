#[doc = "Register `RD_BLK2_DATA2` reader"]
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
    #[doc = "Bits 0:26 - Store the bit \\[3:29\\] of ido configuration parameters."]
    #[inline(always)]
    pub fn ldo_vol_bias_config_high(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bits 27:31 - Store the bit \\[0:4\\] of pvt."]
    #[inline(always)]
    pub fn pvt_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
#[doc = "`RD_BLK2_DATA2` register"]
pub struct RD_BLK2_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_BLK2_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
