#[doc = "Register `ENHANCE_ACK_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ENHANCE_ACK_CFG` writer"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn tx_enh_ack_generate_done_notify(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn tx_enh_ack_generate_done_notify(
        &mut self,
    ) -> crate::FieldWriter<'_, ENHANCE_ACK_CFG_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ENHANCE_ACK_CFG_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ENHANCE_ACK_CFG` register"]
pub struct ENHANCE_ACK_CFG_SPEC;
unsafe impl crate::RegisterSpec for ENHANCE_ACK_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
