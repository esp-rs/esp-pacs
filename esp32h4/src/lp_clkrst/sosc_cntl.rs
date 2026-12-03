#[doc = "Register `SOSC_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SOSC_CNTL` writer"]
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
    #[doc = "Bits 26:31 - Configures the RC_SLOW_CLK frequency,the clock frequency will increase with this field"]
    #[inline(always)]
    pub fn slow_dfreq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 26:31 - Configures the RC_SLOW_CLK frequency,the clock frequency will increase with this field"]
    #[inline(always)]
    pub fn slow_dfreq(&mut self) -> crate::FieldWriter<'_, SOSC_CNTL_SPEC, 6> {
        <crate::FieldWriter<'_, SOSC_CNTL_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`SOSC_CNTL` register"]
pub struct SOSC_CNTL_SPEC;
unsafe impl crate::RegisterSpec for SOSC_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2800_0000;
}
