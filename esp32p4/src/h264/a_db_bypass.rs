#[doc = "Register `A_DB_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_DB_BYPASS` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to bypass video A deblcoking filter. \\\\0: Open the deblock filter\\\\1: Close the deblock filter"]
    #[inline(always)]
    pub fn a_bypass_db_filter(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to bypass video A deblcoking filter. \\\\0: Open the deblock filter\\\\1: Close the deblock filter"]
    #[inline(always)]
    pub fn a_bypass_db_filter(&mut self) -> crate::BitWriter<'_, A_DB_BYPASS_SPEC> {
        <crate::BitWriter<'_, A_DB_BYPASS_SPEC>>::new(self, 0)
    }
}
#[doc = "`A_DB_BYPASS` register"]
pub struct A_DB_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for A_DB_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
