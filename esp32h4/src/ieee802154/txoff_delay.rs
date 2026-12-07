#[doc = "Register `TXOFF_DELAY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TXOFF_DELAY` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn txoff_delay(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn txoff_delay(&mut self) -> crate::FieldWriter<'_, TXOFF_DELAY_SPEC, 6> {
        <crate::FieldWriter<'_, TXOFF_DELAY_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`TXOFF_DELAY` register"]
pub struct TXOFF_DELAY_SPEC;
unsafe impl crate::RegisterSpec for TXOFF_DELAY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
