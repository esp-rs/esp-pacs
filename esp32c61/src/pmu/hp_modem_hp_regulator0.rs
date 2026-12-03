#[doc = "Register `HP_MODEM_HP_REGULATOR0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_MODEM_HP_REGULATOR0` writer"]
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
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_connect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_dbias(&self) -> crate::FieldReader {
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
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_connect_en(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_xpd(
        &mut self,
    ) -> crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_mem_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_slp_logic_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn hp_modem_hp_regulator_dbias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 5> {
        <crate::FieldWriter<'_, HP_MODEM_HP_REGULATOR0_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`HP_MODEM_HP_REGULATOR0` register"]
pub struct HP_MODEM_HP_REGULATOR0_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_HP_REGULATOR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc667_8000;
}
