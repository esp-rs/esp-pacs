#[doc = "Register `LP_CLK_CALI_FOSC_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CLK_CALI_FOSC_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures lp_clk_cali_fosc registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures lp_clk_cali_fosc registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures lp_clk_cali_fosc registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures lp_clk_cali_fosc registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures lp_clk_cali_fosc registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures lp_clk_cali_fosc registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures lp_clk_cali_fosc registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures lp_clk_cali_fosc registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_lp_clk_cali_fosc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set 1 to lock lp_clk_cali_fosc peri_apm configuration"]
    #[inline(always)]
    pub fn lp_clk_cali_fosc_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures lp_clk_cali_fosc registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures lp_clk_cali_fosc registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures lp_clk_cali_fosc registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures lp_clk_cali_fosc registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures lp_clk_cali_fosc registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures lp_clk_cali_fosc registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures lp_clk_cali_fosc registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures lp_clk_cali_fosc registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_lp_clk_cali_fosc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set 1 to lock lp_clk_cali_fosc peri_apm configuration"]
    #[inline(always)]
    pub fn lp_clk_cali_fosc_lock(&mut self) -> crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CALI_FOSC_CTRL_SPEC>>::new(self, 8)
    }
}
#[doc = "`LP_CLK_CALI_FOSC_CTRL` register"]
pub struct LP_CLK_CALI_FOSC_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_CLK_CALI_FOSC_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
