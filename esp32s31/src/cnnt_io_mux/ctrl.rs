#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to use dedicated ctrl signals for SDIO PAD.\\\\ 0: Not use dedicated ctrl signals\\\\ 1: Use dedicated ctrl signals\\\\"]
    #[inline(always)]
    pub fn sdio_pad_pin_ctrl_ded_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to use dedicated ctrl signals for GMAC PAD.\\\\ 0: Not use dedicated ctrl signals\\\\ 1: Use dedicated ctrl signals\\\\"]
    #[inline(always)]
    pub fn gmac_pad_pin_ctrl_ded_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to use dedicated ctrl signals for SDIO PAD.\\\\ 0: Not use dedicated ctrl signals\\\\ 1: Use dedicated ctrl signals\\\\"]
    #[inline(always)]
    pub fn sdio_pad_pin_ctrl_ded_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to use dedicated ctrl signals for GMAC PAD.\\\\ 0: Not use dedicated ctrl signals\\\\ 1: Use dedicated ctrl signals\\\\"]
    #[inline(always)]
    pub fn gmac_pad_pin_ctrl_ded_sel(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
