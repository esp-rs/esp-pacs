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
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn dcdc_done_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn dcdc_on_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn dcdc_on_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn dcdc_fb_res_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn dcdc_fb_res_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn dcdc_ls_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn dcdc_ls_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn dcdc_ds_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn dcdc_ds_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn dcm_cur_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 29 - Enable analog mux to pull PAD TEST_DCDC voltage signal"]
    #[inline(always)]
    pub fn dcdc_en_amux_test(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - SW trigger dcdc on"]
    #[inline(always)]
    pub fn dcdc_on_req(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - SW trigger dcdc off"]
    #[inline(always)]
    pub fn dcdc_off_req(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - SW trigger dcdc enter lightsleep"]
    #[inline(always)]
    pub fn dcdc_lightslp_req(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - SW trigger dcdc enter deepsleep"]
    #[inline(always)]
    pub fn dcdc_deepslp_req(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn dcdc_done_force(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn dcdc_on_force_pu(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn dcdc_on_force_pd(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn dcdc_fb_res_force_pu(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn dcdc_fb_res_force_pd(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn dcdc_ls_force_pu(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn dcdc_ls_force_pd(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - need_des"]
    #[inline(always)]
    pub fn dcdc_ds_force_pu(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn dcdc_ds_force_pd(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 29 - Enable analog mux to pull PAD TEST_DCDC voltage signal"]
    #[inline(always)]
    pub fn dcdc_en_amux_test(&mut self) -> crate::BitWriter<'_, DCM_CTRL_SPEC> {
        <crate::BitWriter<'_, DCM_CTRL_SPEC>>::new(self, 29)
    }
}
#[doc = "`DCM_CTRL` register"]
pub struct DCM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DCM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0000;
}
