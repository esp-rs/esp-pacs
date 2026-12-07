#[doc = "Register `RXDMA_ERR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RXDMA_ERR` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn rxdma_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn rxdma_err(&mut self) -> crate::FieldWriter<'_, RXDMA_ERR_SPEC, 4> {
        <crate::FieldWriter<'_, RXDMA_ERR_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`RXDMA_ERR` register"]
pub struct RXDMA_ERR_SPEC;
unsafe impl crate::RegisterSpec for RXDMA_ERR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
