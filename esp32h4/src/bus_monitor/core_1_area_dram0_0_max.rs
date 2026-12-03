#[doc = "Register `CORE_1_AREA_DRAM0_0_MAX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_AREA_DRAM0_0_MAX` writer"]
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
    #[doc = "Bits 0:31 - Configures the upper bound address of Data bus region 0."]
    #[inline(always)]
    pub fn core_1_area_dram0_0_max(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures the upper bound address of Data bus region 0."]
    #[inline(always)]
    pub fn core_1_area_dram0_0_max(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_AREA_DRAM0_0_MAX_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CORE_1_AREA_DRAM0_0_MAX_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CORE_1_AREA_DRAM0_0_MAX` register"]
pub struct CORE_1_AREA_DRAM0_0_MAX_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_AREA_DRAM0_0_MAX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
