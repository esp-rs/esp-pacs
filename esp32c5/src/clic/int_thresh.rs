#[doc = "Register `INT_THRESH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_THRESH` writer"]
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
    #[doc = "Bits 24:31 - Threshold for machine mode interruption."]
    #[inline(always)]
    pub fn cpu_int_thresh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 24:31 - Threshold for machine mode interruption."]
    #[inline(always)]
    pub fn cpu_int_thresh(&mut self) -> crate::FieldWriter<'_, INT_THRESH_SPEC, 8> {
        <crate::FieldWriter<'_, INT_THRESH_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`INT_THRESH` register"]
pub struct INT_THRESH_SPEC;
unsafe impl crate::RegisterSpec for INT_THRESH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
