#[doc = "Register `RX_TAILING_BITS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_TAILING_BITS` writer"]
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
    #[doc = "Bits 0:15 - write this bits to specify the extra data bit length after getting EOF"]
    #[inline(always)]
    pub fn rx_tailing_bits(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - write this bits to specify the extra data bit length after getting EOF"]
    #[inline(always)]
    pub fn rx_tailing_bits(&mut self) -> crate::FieldWriter<'_, RX_TAILING_BITS_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RX_TAILING_BITS_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`RX_TAILING_BITS` register"]
pub struct RX_TAILING_BITS_SPEC;
unsafe impl crate::RegisterSpec for RX_TAILING_BITS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
