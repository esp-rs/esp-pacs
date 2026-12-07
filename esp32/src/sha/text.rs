#[doc = "Register `TEXT%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TEXT%s` writer"]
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
    #[doc = "Bits 0:31 - SHA Message block and hash result register."]
    #[inline(always)]
    pub fn text(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - SHA Message block and hash result register."]
    #[inline(always)]
    pub fn text(&mut self) -> crate::FieldWriter<'_, TEXT_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TEXT_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TEXT%s` register"]
pub struct TEXT_SPEC;
unsafe impl crate::RegisterSpec for TEXT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
