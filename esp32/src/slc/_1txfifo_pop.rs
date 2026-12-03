#[doc = "Register `_1TXFIFO_POP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_1TXFIFO_POP` writer"]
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
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn slc1_txfifo_rdata(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc1_txfifo_pop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc1_txfifo_pop(&mut self) -> crate::BitWriter<'_, _1TXFIFO_POP_SPEC> {
        <crate::BitWriter<'_, _1TXFIFO_POP_SPEC>>::new(self, 16)
    }
}
#[doc = "`_1TXFIFO_POP` register"]
pub struct _1TXFIFO_POP_SPEC;
unsafe impl crate::RegisterSpec for _1TXFIFO_POP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
