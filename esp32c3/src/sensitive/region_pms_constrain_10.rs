#[doc = "Register `REGION_PMS_CONSTRAIN_10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION_PMS_CONSTRAIN_10` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:29 - region_pms_constrain_addr_7"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_7(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x3fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:29 - region_pms_constrain_addr_7"]
    #[inline(always)]
    pub fn region_pms_constrain_addr_7(
        &mut self,
    ) -> crate::FieldWriter<'_, REGION_PMS_CONSTRAIN_10_SPEC, 30, u32> {
        <crate::FieldWriter<'_, REGION_PMS_CONSTRAIN_10_SPEC, 30, u32>>::new(self, 0)
    }
}
#[doc = "`REGION_PMS_CONSTRAIN_10` register"]
pub struct REGION_PMS_CONSTRAIN_10_SPEC;
unsafe impl crate::RegisterSpec for REGION_PMS_CONSTRAIN_10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
