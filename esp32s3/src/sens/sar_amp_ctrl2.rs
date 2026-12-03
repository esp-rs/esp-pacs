#[doc = "Register `SAR_AMP_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_AMP_CTRL2` writer"]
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
    #[doc = "Bit 0 - no public"]
    #[inline(always)]
    pub fn sar_sar1_dac_xpd_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - no public"]
    #[inline(always)]
    pub fn sar_xpd_sar_amp_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - no public"]
    #[inline(always)]
    pub fn sar_amp_rst_fb_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - no public"]
    #[inline(always)]
    pub fn sar_amp_short_ref_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - no public"]
    #[inline(always)]
    pub fn sar_amp_short_ref_gnd_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - no public"]
    #[inline(always)]
    pub fn sar_xpd_sar_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - no public"]
    #[inline(always)]
    pub fn sar_rstb_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 16:31 - no public"]
    #[inline(always)]
    pub fn sar_amp_wait3(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - no public"]
    #[inline(always)]
    pub fn sar_sar1_dac_xpd_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - no public"]
    #[inline(always)]
    pub fn sar_xpd_sar_amp_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - no public"]
    #[inline(always)]
    pub fn sar_amp_rst_fb_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - no public"]
    #[inline(always)]
    pub fn sar_amp_short_ref_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - no public"]
    #[inline(always)]
    pub fn sar_amp_short_ref_gnd_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - no public"]
    #[inline(always)]
    pub fn sar_xpd_sar_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - no public"]
    #[inline(always)]
    pub fn sar_rstb_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_AMP_CTRL2_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 16:31 - no public"]
    #[inline(always)]
    pub fn sar_amp_wait3(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL2_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SAR_AMP_CTRL2` register"]
pub struct SAR_AMP_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_AMP_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x000a_0000;
}
