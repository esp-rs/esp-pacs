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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn tie_low_cali_xtal_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn tie_high_cali_xtal_icg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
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
    pub fn tie_low_cali_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_pll_icg(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn tie_low_global_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn tie_low_i2c_retention(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:10 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_pll_i2c(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 7)
    }
    #[doc = "Bits 11:14 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_pll(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 11)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn tie_low_xpd_xtal(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn tie_high_cali_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:20 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_pll_icg(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn tie_high_global_xtal_icg(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn tie_high_i2c_retention(&mut self) -> crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC> {
        <crate::BitWriter<'_, IMM_HP_CK_POWER_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_pll_i2c(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:30 - need_des"]
    #[inline(always)]
    pub fn tie_high_xpd_pll(&mut self) -> crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, IMM_HP_CK_POWER_SPEC, 4>>::new(self, 27)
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
