#[doc = "Register `HP_ACTIVE_HP_REGULATOR0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_HP_REGULATOR0` writer"]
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
    #[doc = "Bits 4:8 - need_des"]
    #[inline(always)]
    pub fn lp_dbias_vol(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:13 - need_des"]
    #[inline(always)]
    pub fn hp_dbias_vol(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x1f) as u8)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn dig_regulator0_dbias_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_connect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_mem_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_logic_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_mem_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_logic_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn dig_dbias_init(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn dig_regulator0_dbias_sel(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_connect_en(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_mem_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_logic_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_mem_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_slp_logic_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 5> {
        <crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR0_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`HP_ACTIVE_HP_REGULATOR0` register"]
pub struct HP_ACTIVE_HP_REGULATOR0_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_HP_REGULATOR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc667_f180;
}
