#[doc = "Register `ACK_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ACK_NUM` writer"]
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
    #[doc = "Bits 0:2 - Configures the number of acknowledgements used in software flow control."]
    #[inline(always)]
    pub fn ack_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the number of acknowledgements used in software flow control."]
    #[inline(always)]
    pub fn ack_num(&mut self) -> crate::FieldWriter<'_, ACK_NUM_SPEC, 3> {
        <crate::FieldWriter<'_, ACK_NUM_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - Configures whether or not load acknowledgements.\\\\ 0: Not load\\\\ 1: Load\\\\"]
    #[inline(always)]
    pub fn load(&mut self) -> crate::BitWriter<'_, ACK_NUM_SPEC> {
        <crate::BitWriter<'_, ACK_NUM_SPEC>>::new(self, 3)
    }
}
#[doc = "`ACK_NUM` register"]
pub struct ACK_NUM_SPEC;
unsafe impl crate::RegisterSpec for ACK_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
