#[doc = "Register `SIGMADELTA_MISC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SIGMADELTA_MISC` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable the clock for sigma delta modulation.\\\\ 0: Not enable\\\\ 1: Enable\\\\%\\label{fielddesc:GPIOSDSPISWAP}- \\[GPIOSD_SPI_SWAP\\] Reserved."]
    #[inline(always)]
    pub fn sigmadelta_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether or not to enable the clock for sigma delta modulation.\\\\ 0: Not enable\\\\ 1: Enable\\\\%\\label{fielddesc:GPIOSDSPISWAP}- \\[GPIOSD_SPI_SWAP\\] Reserved."]
    #[inline(always)]
    pub fn sigmadelta_clk_en(&mut self) -> crate::BitWriter<'_, SIGMADELTA_MISC_SPEC> {
        <crate::BitWriter<'_, SIGMADELTA_MISC_SPEC>>::new(self, 0)
    }
}
#[doc = "`SIGMADELTA_MISC` register"]
pub struct SIGMADELTA_MISC_SPEC;
unsafe impl crate::RegisterSpec for SIGMADELTA_MISC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
