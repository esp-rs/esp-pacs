#[doc = "Register `CORE_0_AREA_DRAM0_0_MIN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_0_AREA_DRAM0_0_MIN` writer"]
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
    #[doc = "Bits 0:31 - Configures the lower bound address of Data bus region 0."]
    #[inline(always)]
    pub fn core_0_area_dram0_0_min(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures the lower bound address of Data bus region 0."]
    #[inline(always)]
    pub fn core_0_area_dram0_0_min(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_0_AREA_DRAM0_0_MIN_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CORE_0_AREA_DRAM0_0_MIN_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CORE_0_AREA_DRAM0_0_MIN` register"]
pub struct CORE_0_AREA_DRAM0_0_MIN_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_AREA_DRAM0_0_MIN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
