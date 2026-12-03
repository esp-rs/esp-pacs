#[doc = "Register `WORLD_DRAM0_PIF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WORLD_DRAM0_PIF` writer"]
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
    #[doc = "Bits 0:1 - this field is used to read current world of Dram0 bus and PIF bus"]
    #[inline(always)]
    pub fn world_dram0_pif(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - this field is used to read current world of Dram0 bus and PIF bus"]
    #[inline(always)]
    pub fn world_dram0_pif(&mut self) -> crate::FieldWriter<'_, WORLD_DRAM0_PIF_SPEC, 2> {
        <crate::FieldWriter<'_, WORLD_DRAM0_PIF_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`WORLD_DRAM0_PIF` register"]
pub struct WORLD_DRAM0_PIF_SPEC;
unsafe impl crate::RegisterSpec for WORLD_DRAM0_PIF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
