#[doc = "Register `HP_ACTIVE_BIAS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_BIAS` writer"]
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
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcdc_ccm_enb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcdc_clear_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pmu_dpcur_bias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:16 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pmu_dsfmos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x0f) as u8)
    }
    #[doc = "Bits 17:21 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcm_vset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:23 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcm_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_trx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bias(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_discnnt_dig_rtc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_cur(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn sleep(&self) -> crate::BitReader {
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
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcdc_ccm_enb(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcdc_clear_rdy(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pmu_dpcur_bias(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:16 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_pmu_dsfmos(&mut self) -> crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 4> {
        <crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 4>>::new(self, 13)
    }
    #[doc = "Bits 17:21 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcm_vset(&mut self) -> crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 5> {
        <crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:23 - need_des"]
    #[inline(always)]
    pub fn hp_active_dcm_mode(&mut self) -> crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BIAS_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_trx(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_bias(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_active_discnnt_dig_rtc(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_pd_cur(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn sleep(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BIAS_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_ACTIVE_BIAS` register"]
pub struct HP_ACTIVE_BIAS_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_BIAS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x012e_da00;
}
