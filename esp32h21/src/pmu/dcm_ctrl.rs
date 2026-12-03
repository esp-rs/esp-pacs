#[doc = "Register `DCM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCM_CTRL` writer"]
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
    pub fn dsfmos_use_por(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn dcdc_pcur_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn dcdc_bias_cal_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn dcdc_ccm_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn dcdc_vcm_enb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn dcdc_ccm_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn dcdc_vcm_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn dcdc_rdy_clr(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn dsfmos_use_por(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn dcdc_dcm_update(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn dcdc_pcur_limit(&mut self) -> crate::FieldWriter<'_, DCM_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DCM_CTRL_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn dcdc_ccm_sw_en(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn dcdc_vcm_enb(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn dcdc_rdy_clr(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`DCM_CTRL` register"]
pub struct DCM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DCM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4480_0001;
}
