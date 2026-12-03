#[doc = "Register `LP_AONCLKRST_LP_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_LP_RST_EN` writer"]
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
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_huk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_anaperi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_wdt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_timer(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_rtc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_mailbox(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_aonefusereg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_ram(&self) -> crate::BitReader {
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
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_huk(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_anaperi(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_wdt(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_timer(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_rtc(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_mailbox(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_aonefusereg(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_rst_en_lp_ram(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_RST_EN_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_AONCLKRST_LP_RST_EN` register"]
pub struct LP_AONCLKRST_LP_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_LP_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
