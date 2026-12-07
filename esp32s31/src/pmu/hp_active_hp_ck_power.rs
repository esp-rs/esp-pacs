#[doc = "Register `HP_ACTIVE_HP_CK_POWER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_HP_CK_POWER` writer"]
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
    #[doc = "Bit 19 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtalx2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_iso_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_retention(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bb_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_pll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn hp_active_xpd_apll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn hp_active_xpd_mpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_pll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn hp_active_xpd_apll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn hp_active_xpd_mpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 19 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtalx2(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_iso_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_retention(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bb_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_pll_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn hp_active_xpd_apll_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn hp_active_xpd_mpll_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_pll(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn hp_active_xpd_apll(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn hp_active_xpd_mpll(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 30)
    }
}
#[doc = "`HP_ACTIVE_HP_CK_POWER` register"]
pub struct HP_ACTIVE_HP_CK_POWER_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_HP_CK_POWER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
