#[doc = "Register `PLCP2%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLCP2%s` writer"]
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
    #[doc = "Bit 5 - meaning unknown, set to one for TX"]
    #[inline(always)]
    pub fn unknown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - meaning unknown, set to one for TX"]
    #[inline(always)]
    pub fn unknown(&mut self) -> crate::BitWriter<'_, PLCP2_SPEC> {
        <crate::BitWriter<'_, PLCP2_SPEC>>::new(self, 5)
    }
}
#[doc = "`PLCP2%s` register"]
pub struct PLCP2_SPEC;
unsafe impl crate::RegisterSpec for PLCP2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
