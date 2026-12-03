#[doc = "Register `SAR_AMP_CTRL3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_AMP_CTRL3` writer"]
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
    #[doc = "Bits 0:3 - Control of DAC. 4’b0010: disable DAC. 4’b0000: power up DAC by FSM. 4’b0011: power up DAC by software."]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn xpd_sar_amp_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn amp_rst_fb_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn amp_short_ref_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn xpd_sar_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn sar_rstb_fsm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Control of DAC. 4’b0010: disable DAC. 4’b0000: power up DAC by FSM. 4’b0011: power up DAC by software."]
    #[inline(always)]
    pub fn sar1_dac_xpd_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn xpd_sar_amp_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn amp_rst_fb_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn amp_short_ref_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn amp_short_ref_gnd_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn xpd_sar_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn sar_rstb_fsm(&mut self) -> crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4> {
        <crate::FieldWriter<'_, SAR_AMP_CTRL3_SPEC, 4>>::new(self, 24)
    }
}
#[doc = "`SAR_AMP_CTRL3` register"]
pub struct SAR_AMP_CTRL3_SPEC;
unsafe impl crate::RegisterSpec for SAR_AMP_CTRL3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0073_38f3;
}
