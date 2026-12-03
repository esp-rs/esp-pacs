#[doc = "Register `IMM_HP_CK_POWER_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IMM_HP_CK_POWER_1` writer"]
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
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tie_low_xpd_apll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tie_low_xpd_mpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tie_low_xpd_apll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tie_low_xpd_mpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tie_low_global_bbpll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tie_low_global_apll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tie_low_global_mpll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tie_high_global_bbpll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn tie_high_global_apll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tie_high_global_mpll_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tie_high_xpd_apll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tie_high_xpd_mpll_i2c(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn tie_high_xpd_apll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn tie_high_xpd_mpll(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_pll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn tie_low_xpd_apll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn tie_low_xpd_mpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_pll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn tie_low_xpd_bbpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn tie_low_xpd_apll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn tie_low_xpd_mpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_pll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn tie_low_global_bbpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn tie_low_global_apll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn tie_low_global_mpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 19 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_pll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn tie_high_global_bbpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn tie_high_global_apll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn tie_high_global_mpll_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_pll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn tie_high_xpd_apll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn tie_high_xpd_mpll_i2c(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_pll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn tie_high_xpd_bbpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn tie_high_xpd_apll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn tie_high_xpd_mpll(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_1_SPEC>>::new(self, 30)
    }
}
#[doc = "`IMM_HP_CK_POWER_1` register"]
pub struct IMM_HP_CK_POWER_1_SPEC;
unsafe impl crate::RegisterSpec for IMM_HP_CK_POWER_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
