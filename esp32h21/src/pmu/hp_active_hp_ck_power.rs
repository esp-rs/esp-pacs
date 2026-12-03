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
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_iso_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_retention(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bb_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll(&self) -> crate::BitReader {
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
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_iso_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_i2c_retention(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bb_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bbpll(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_CK_POWER_SPEC> {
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
