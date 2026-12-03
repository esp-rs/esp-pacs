#[doc = "Register `OUT_PUSH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PUSH` writer"]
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
    #[doc = "Bits 0:8 - Configures whether to push data into AHB_DMA FIFO.\\\\0: Invalid. No effect\\\\1: Push\\\\"]
    #[inline(always)]
    pub fn outfifo_wdata(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - Configures whether to push data into AHB_DMA FIFO.\\\\0: Invalid. No effect\\\\1: Push\\\\"]
    #[inline(always)]
    pub fn outfifo_wdata(&mut self) -> crate::FieldWriter<'_, OUT_PUSH_SPEC, 9, u16> {
        <crate::FieldWriter<'_, OUT_PUSH_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - Configures the data that need to be pushed into AHB_DMA FIFO."]
    #[inline(always)]
    pub fn outfifo_push(&mut self) -> crate::BitWriter<'_, OUT_PUSH_SPEC> {
        <crate::BitWriter<'_, OUT_PUSH_SPEC>>::new(self, 9)
    }
}
#[doc = "`OUT_PUSH` register"]
pub struct OUT_PUSH_SPEC;
unsafe impl crate::RegisterSpec for OUT_PUSH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
