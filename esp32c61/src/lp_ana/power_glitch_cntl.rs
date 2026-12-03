#[doc = "Register `POWER_GLITCH_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_GLITCH_CNTL` writer"]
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
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn power_glitch_reset_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn power_glitch_reset_ena(&mut self) -> crate::FieldWriter<'_, POWER_GLITCH_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_GLITCH_CNTL_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`POWER_GLITCH_CNTL` register"]
pub struct POWER_GLITCH_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_GLITCH_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
