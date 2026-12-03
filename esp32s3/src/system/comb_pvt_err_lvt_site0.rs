#[doc = "Register `COMB_PVT_ERR_LVT_SITE0` reader"]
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
    #[doc = "Bits 0:15 - Error counter"]
    #[inline(always)]
    pub fn err_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`COMB_PVT_ERR_LVT_SITE0` register"]
pub struct COMB_PVT_ERR_LVT_SITE0_SPEC;
unsafe impl crate::RegisterSpec for COMB_PVT_ERR_LVT_SITE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
