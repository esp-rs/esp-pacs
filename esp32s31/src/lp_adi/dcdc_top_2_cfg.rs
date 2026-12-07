#[doc = "Register `DCDC_TOP_2_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCDC_TOP_2_CFG` writer"]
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
    #[doc = "Bits 0:1 - DCDC 2 dreg mode"]
    #[inline(always)]
    pub fn dcdc_top_2_dreg_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - 1: clear vcm rdy signal"]
    #[inline(always)]
    pub fn dcdc_top_2_clear_vcm_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:5 - Current limit config"]
    #[inline(always)]
    pub fn dcdc_top_2_ifsm_pcur_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - DCDC 2 dreg mode"]
    #[inline(always)]
    pub fn dcdc_top_2_dreg_mode(&mut self) -> crate::FieldWriter<'_, DCDC_TOP_2_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, DCDC_TOP_2_CFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - 1: clear vcm rdy signal"]
    #[inline(always)]
    pub fn dcdc_top_2_clear_vcm_rdy(&mut self) -> crate::BitWriter<'_, DCDC_TOP_2_CFG_SPEC> {
        <crate::BitWriter<'_, DCDC_TOP_2_CFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:5 - Current limit config"]
    #[inline(always)]
    pub fn dcdc_top_2_ifsm_pcur_limit(&mut self) -> crate::FieldWriter<'_, DCDC_TOP_2_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, DCDC_TOP_2_CFG_SPEC, 3>>::new(self, 3)
    }
}
#[doc = "`DCDC_TOP_2_CFG` register"]
pub struct DCDC_TOP_2_CFG_SPEC;
unsafe impl crate::RegisterSpec for DCDC_TOP_2_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
