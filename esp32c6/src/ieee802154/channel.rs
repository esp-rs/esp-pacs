#[doc = "Register `CHANNEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHANNEL` writer"]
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
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn hop(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn hop(&mut self) -> crate::FieldWriter<'_, CHANNEL_SPEC, 7> {
        <crate::FieldWriter<'_, CHANNEL_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`CHANNEL` register"]
pub struct CHANNEL_SPEC;
unsafe impl crate::RegisterSpec for CHANNEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
