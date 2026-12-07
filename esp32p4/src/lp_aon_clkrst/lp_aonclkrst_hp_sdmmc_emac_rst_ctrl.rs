#[doc = "Register `LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL` writer"]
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
    #[doc = "Bit 28 - hp sdmmc reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_sdmmc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - hp sdmmc force norst"]
    #[inline(always)]
    pub fn lp_aonclkrst_force_norst_sdmmc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - hp emac reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_emac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - hp emac force norst"]
    #[inline(always)]
    pub fn lp_aonclkrst_force_norst_emac(&self) -> crate::BitReader {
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
    #[doc = "Bit 28 - hp sdmmc reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_sdmmc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - hp sdmmc force norst"]
    #[inline(always)]
    pub fn lp_aonclkrst_force_norst_sdmmc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - hp emac reset en"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_emac(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - hp emac force norst"]
    #[inline(always)]
    pub fn lp_aonclkrst_force_norst_emac(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL` register"]
pub struct LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HP_SDMMC_EMAC_RST_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
