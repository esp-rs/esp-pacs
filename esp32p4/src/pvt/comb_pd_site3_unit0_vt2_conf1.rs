#[doc = "Register `COMB_PD_SITE3_UNIT0_VT2_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMB_PD_SITE3_UNIT0_VT2_CONF1` writer"]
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
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn monitor_en_vt2_pd_site3_unit0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:9 - needs field desc"]
    #[inline(always)]
    pub fn delay_limit_vt2_pd_site3_unit0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0xff) as u8)
    }
    #[doc = "Bits 23:30 - needs field desc"]
    #[inline(always)]
    pub fn delay_num_o_vt2_pd_site3_unit0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
    }
    #[doc = "Bit 31 - needs field desc"]
    #[inline(always)]
    pub fn timing_err_vt2_pd_site3_unit0(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn monitor_en_vt2_pd_site3_unit0(
        &mut self,
    ) -> crate::BitWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC> {
        <crate::BitWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - needs field desc"]
    #[inline(always)]
    pub fn timing_err_cnt_clr_vt2_pd_site3_unit0(
        &mut self,
    ) -> crate::BitWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC> {
        <crate::BitWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:9 - needs field desc"]
    #[inline(always)]
    pub fn delay_limit_vt2_pd_site3_unit0(
        &mut self,
    ) -> crate::FieldWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC, 8>>::new(self, 2)
    }
}
#[doc = "`COMB_PD_SITE3_UNIT0_VT2_CONF1` register"]
pub struct COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC;
unsafe impl crate::RegisterSpec for COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x50;
}
