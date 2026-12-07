#[doc = "Register `SAR_MEAS_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS_CTRL2` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn xpd_sar_amp_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn amp_rst_fb_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn amp_short_ref_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn xpd_sar_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sar_rstb_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn sar2_rstb_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn amp_rst_fb_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn amp_short_ref_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 17:18"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_force(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn xpd_sar_amp_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn amp_rst_fb_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn amp_short_ref_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn xpd_sar_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn sar_rstb_fsm_idle(&mut self) -> crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS_CTRL2_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn sar2_rstb_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn amp_rst_fb_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn amp_short_ref_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2>>::new(self, 15)
    }
    #[doc = "Bits 17:18"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_force(&mut self) -> crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_MEAS_CTRL2_SPEC, 2>>::new(self, 17)
    }
}
#[doc = "`SAR_MEAS_CTRL2` register"]
pub struct SAR_MEAS_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
