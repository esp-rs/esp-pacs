#[doc = "Register `HP_ACTIVE_DIG_POWER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_DIG_POWER` writer"]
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
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn hp_active_vdd_spi_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_alive_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_mem_dslp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_mem_pd_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_modem_top_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_cnnt_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_cpu_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_modem_pwr_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_top_pd_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn hp_active_vdd_spi_pd_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_alive_pd_en(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_mem_dslp(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_mem_pd_en(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_DIG_POWER_SPEC, 4> {
        <crate::FieldWriter<'_, HP_ACTIVE_DIG_POWER_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_modem_top_pd_en(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_cnnt_pd_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_hp_cpu_pd_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_modem_pwr_pd_en(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_top_pd_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_DIG_POWER_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_ACTIVE_DIG_POWER` register"]
pub struct HP_ACTIVE_DIG_POWER_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_DIG_POWER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
