#[doc = "Register `CORE_0_REGION_PMS_CONSTRAIN_13` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_REGION_PMS_CONSTRAIN_13` writer"]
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
    #[doc = "Bits 0:29 - Region 9 end address and Region 10 start address for core0."]
    #[inline(always)]
    pub fn core_0_region_pms_constrain_addr_10(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:29 - Region 9 end address and Region 10 start address for core0."]
    #[inline(always)]
    pub fn core_0_region_pms_constrain_addr_10(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_REGION_PMS_CONSTRAIN_13_SPEC, 30, u32> {
        <crate::FieldWriter<'_, CORE_0_REGION_PMS_CONSTRAIN_13_SPEC, 30, u32>>::new(self, 0)
    }
}
#[doc = "`CORE_0_REGION_PMS_CONSTRAIN_13` register"]
pub struct CORE_0_REGION_PMS_CONSTRAIN_13_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_REGION_PMS_CONSTRAIN_13_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
