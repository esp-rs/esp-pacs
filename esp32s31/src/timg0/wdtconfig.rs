#[doc = "Register `WDTCONFIG%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WDTCONFIG%s` writer"]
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
    #[doc = "Bits 0:31 - Configures the stage 0 timeout value. Valid only when write protection is disabled. \\\\ Measurement unit: mwdt_clk \\\\"]
    #[inline(always)]
    pub fn hold(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures the stage 0 timeout value. Valid only when write protection is disabled. \\\\ Measurement unit: mwdt_clk \\\\"]
    #[inline(always)]
    pub fn hold(&mut self) -> crate::FieldWriter<'_, WDTCONFIG_SPEC, 32, u32> {
        <crate::FieldWriter<'_, WDTCONFIG_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`WDTCONFIG%s` register"]
pub struct WDTCONFIG_SPEC;
unsafe impl crate::RegisterSpec for WDTCONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x018c_ba80;
}
