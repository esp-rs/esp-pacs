#[doc = "Register `REGION%s_ADDR_END` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGION%s_ADDR_END` writer"]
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
    #[doc = "Bits 0:31 - Configures end address of region %s."]
    #[inline(always)]
    pub fn region_addr_end(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures end address of region %s."]
    #[inline(always)]
    pub fn region_addr_end(&mut self) -> crate::FieldWriter<'_, REGION_ADDR_END_SPEC, 32, u32> {
        <crate::FieldWriter<'_, REGION_ADDR_END_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`REGION%s_ADDR_END` register"]
pub struct REGION_ADDR_END_SPEC;
unsafe impl crate::RegisterSpec for REGION_ADDR_END_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
