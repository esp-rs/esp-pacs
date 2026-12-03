#[doc = "Register `WDTCONFIG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WDTCONFIG1` writer"]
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
    #[doc = "Bits 16:31 - Configures MWDT clock prescaler value. Valid only when write protection is disabled. \\\\ MWDT clock period = MWDT's clock source period * TIMG_WDT_CLK_PRESCALE. \\\\"]
    #[inline(always)]
    pub fn wdt_clk_prescale(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to reset WDT 's clock divider counter. \\\\ 0: No effect \\\\ 1: Reset \\\\"]
    #[inline(always)]
    pub fn wdt_divcnt_rst(&mut self) -> crate::BitWriter<'_, WDTCONFIG1_SPEC> {
        <crate::BitWriter<'_, WDTCONFIG1_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configures MWDT clock prescaler value. Valid only when write protection is disabled. \\\\ MWDT clock period = MWDT's clock source period * TIMG_WDT_CLK_PRESCALE. \\\\"]
    #[inline(always)]
    pub fn wdt_clk_prescale(&mut self) -> crate::FieldWriter<'_, WDTCONFIG1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, WDTCONFIG1_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`WDTCONFIG1` register"]
pub struct WDTCONFIG1_SPEC;
unsafe impl crate::RegisterSpec for WDTCONFIG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0000;
}
