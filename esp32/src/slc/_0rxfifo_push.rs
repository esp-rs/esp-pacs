#[doc = "Register `_0RXFIFO_PUSH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_0RXFIFO_PUSH` writer"]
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
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn slc0_rxfifo_wdata(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc0_rxfifo_push(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:8"]
    #[inline(always)]
    pub fn slc0_rxfifo_wdata(&mut self) -> crate::FieldWriter<'_, _0RXFIFO_PUSH_SPEC, 9, u16> {
        <crate::FieldWriter<'_, _0RXFIFO_PUSH_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn slc0_rxfifo_push(&mut self) -> crate::BitWriter<'_, _0RXFIFO_PUSH_SPEC> {
        <crate::BitWriter<'_, _0RXFIFO_PUSH_SPEC>>::new(self, 16)
    }
}
#[doc = "`_0RXFIFO_PUSH` register"]
pub struct _0RXFIFO_PUSH_SPEC;
unsafe impl crate::RegisterSpec for _0RXFIFO_PUSH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
