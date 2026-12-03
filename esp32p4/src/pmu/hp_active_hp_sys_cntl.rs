#[doc = "Register `HP_ACTIVE_HP_SYS_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_HP_SYS_CNTL` writer"]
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
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_power_det_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn hp_active_uart_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_active_lp_pad_hold_all(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_pad_hold_all(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pad_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pause_wdt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_cpu_stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_power_det_bypass(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn hp_active_uart_wakeup_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_active_lp_pad_hold_all(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_pad_hold_all(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pad_slp_sel(
        &mut self,
    ) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pause_wdt(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_cpu_stall(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_HP_SYS_CNTL_SPEC>>::new(self, 29)
    }
}
#[doc = "`HP_ACTIVE_HP_SYS_CNTL` register"]
pub struct HP_ACTIVE_HP_SYS_CNTL_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_HP_SYS_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
