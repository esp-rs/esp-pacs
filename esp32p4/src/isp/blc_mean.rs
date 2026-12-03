#[doc = "Register `BLC_MEAN` reader"]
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
    #[doc = "Bits 0:7 - this field represents the average black value of bottom right channel"]
    #[inline(always)]
    pub fn blc_r3_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field represents the average black value of bottom left channel"]
    #[inline(always)]
    pub fn blc_r2_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field represents the average black value of top right channel"]
    #[inline(always)]
    pub fn blc_r1_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field represents the average black value of top left channel"]
    #[inline(always)]
    pub fn blc_r0_mean(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`BLC_MEAN` register"]
pub struct BLC_MEAN_SPEC;
unsafe impl crate::RegisterSpec for BLC_MEAN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
