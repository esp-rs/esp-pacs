#[doc = "Register `RETENTION_LINK_BASE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RETENTION_LINK_BASE` writer"]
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
    #[doc = "Bits 0:26 - retention dma link base"]
    #[inline(always)]
    pub fn link_base_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:26 - retention dma link base"]
    #[inline(always)]
    pub fn link_base_addr(&mut self) -> crate::FieldWriter<'_, RETENTION_LINK_BASE_SPEC, 27, u32> {
        <crate::FieldWriter<'_, RETENTION_LINK_BASE_SPEC, 27, u32>>::new(self, 0)
    }
}
#[doc = "`RETENTION_LINK_BASE` register"]
pub struct RETENTION_LINK_BASE_SPEC;
unsafe impl crate::RegisterSpec for RETENTION_LINK_BASE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
