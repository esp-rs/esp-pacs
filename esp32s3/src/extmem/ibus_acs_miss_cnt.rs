#[doc = "Register `IBUS_ACS_MISS_CNT` reader"]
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
    #[doc = "Bits 0:31 - The bits are used to count the number of the cache miss caused by ibus access flash/spiram."]
    #[inline(always)]
    pub fn ibus_acs_miss_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IBUS_ACS_MISS_CNT` register"]
pub struct IBUS_ACS_MISS_CNT_SPEC;
unsafe impl crate::RegisterSpec for IBUS_ACS_MISS_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
