#[doc = "Register `IMM_HP_CK_POWER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IMM_HP_CK_POWER` writer"]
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
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_bbpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn tie_low_i2c_retention(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_bb_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_xtal(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_xtalx2_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_xtalx2(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn tie_high_xtalx2(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_xtalx2_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_bbpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn tie_high_i2c_retention(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_bb_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_xtal(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_HP_CK_POWER` register"]
pub struct IMM_HP_CK_POWER_SPEC;
unsafe impl crate::RegisterSpec for IMM_HP_CK_POWER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
