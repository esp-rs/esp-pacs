#[doc = "Register `CK_GLITCH_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CK_GLITCH_CNTL` writer"]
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
    #[doc = "Bits 27:30 - enable powerglitch or not"]
    #[inline(always)]
    pub fn pwr_glitch_reset_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x0f) as u8)
    }
    #[doc = "Bit 31 - reserved"]
    #[inline(always)]
    pub fn ck_glitch_reset_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 27:30 - enable powerglitch or not"]
    #[inline(always)]
    pub fn pwr_glitch_reset_ena(&mut self) -> crate::FieldWriter<'_, CK_GLITCH_CNTL_SPEC, 4> {
        <crate::FieldWriter<'_, CK_GLITCH_CNTL_SPEC, 4>>::new(self, 27)
    }
    #[doc = "Bit 31 - reserved"]
    #[inline(always)]
    pub fn ck_glitch_reset_ena(&mut self) -> crate::BitWriter<'_, CK_GLITCH_CNTL_SPEC> {
        <crate::BitWriter<'_, CK_GLITCH_CNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`CK_GLITCH_CNTL` register"]
pub struct CK_GLITCH_CNTL_SPEC;
unsafe impl crate::RegisterSpec for CK_GLITCH_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
