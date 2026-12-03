#[doc = "Register `SAR_MEAS2_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS2_CTRL1` writer"]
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
    #[doc = "Bits 0:2 - saradc2_cntl_fsm"]
    #[inline(always)]
    pub fn sar_sar2_cntl_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - rtc control pwdet enable"]
    #[inline(always)]
    pub fn sar_sar2_pwdet_cal_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - rtc control pkdet enable"]
    #[inline(always)]
    pub fn sar_sar2_pkdet_cal_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - SAR2_EN_TEST"]
    #[inline(always)]
    pub fn sar_sar2_en_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - no public"]
    #[inline(always)]
    pub fn sar_sar2_rstb_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:15 - no public"]
    #[inline(always)]
    pub fn sar_sar2_standby_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - no public"]
    #[inline(always)]
    pub fn sar_sar2_rstb_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - no public"]
    #[inline(always)]
    pub fn sar_sar2_xpd_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - rtc control pwdet enable"]
    #[inline(always)]
    pub fn sar_sar2_pwdet_cal_en(&mut self) -> crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - rtc control pkdet enable"]
    #[inline(always)]
    pub fn sar_sar2_pkdet_cal_en(&mut self) -> crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - SAR2_EN_TEST"]
    #[inline(always)]
    pub fn sar_sar2_en_test(&mut self) -> crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS2_CTRL1_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - no public"]
    #[inline(always)]
    pub fn sar_sar2_rstb_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:15 - no public"]
    #[inline(always)]
    pub fn sar_sar2_standby_wait(&mut self) -> crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - no public"]
    #[inline(always)]
    pub fn sar_sar2_rstb_wait(&mut self) -> crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - no public"]
    #[inline(always)]
    pub fn sar_sar2_xpd_wait(&mut self) -> crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_MEAS2_CTRL1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`SAR_MEAS2_CTRL1` register"]
pub struct SAR_MEAS2_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS2_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0702_0200;
}
