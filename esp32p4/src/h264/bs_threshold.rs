#[doc = "Register `BS_THRESHOLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BS_THRESHOLD` writer"]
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
    #[doc = "Bits 0:6 - Configures bitstream buffer overflow threshold. This value should be bigger than the encode bytes of one 4x4 submb."]
    #[inline(always)]
    pub fn bs_buffer_threshold(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:6 - Configures bitstream buffer overflow threshold. This value should be bigger than the encode bytes of one 4x4 submb."]
    #[inline(always)]
    pub fn bs_buffer_threshold(&mut self) -> crate::FieldWriter<'_, BS_THRESHOLD_SPEC, 7> {
        <crate::FieldWriter<'_, BS_THRESHOLD_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`BS_THRESHOLD` register"]
pub struct BS_THRESHOLD_SPEC;
unsafe impl crate::RegisterSpec for BS_THRESHOLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x30;
}
