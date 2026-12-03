#[doc = "Register `ACK_FRAME_PENDING_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ACK_FRAME_PENDING_EN` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ack_frame_pending_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ack_tx_ack_timeout(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn ack_frame_pending_en(&mut self) -> crate::BitWriter<'_, ACK_FRAME_PENDING_EN_SPEC> {
        <crate::BitWriter<'_, ACK_FRAME_PENDING_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ack_tx_ack_timeout(
        &mut self,
    ) -> crate::FieldWriter<'_, ACK_FRAME_PENDING_EN_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ACK_FRAME_PENDING_EN_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`ACK_FRAME_PENDING_EN` register"]
pub struct ACK_FRAME_PENDING_EN_SPEC;
unsafe impl crate::RegisterSpec for ACK_FRAME_PENDING_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
