#[doc = "Register `COMB_PD_SITE3_UNIT3_VT0_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMB_PD_SITE3_UNIT3_VT0_CONF2` writer"]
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
    #[doc = "Bits 0:1 - needs field desc"]
    #[inline(always)]
    pub fn monitor_edg_mod_vt0_pd_site3_unit3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 15 - needs field desc"]
    #[inline(always)]
    pub fn delay_ovf_vt0_pd_site3_unit3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31 - needs field desc"]
    #[inline(always)]
    pub fn timing_err_cnt_o_vt0_pd_site3_unit3(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:1 - needs field desc"]
    #[inline(always)]
    pub fn monitor_edg_mod_vt0_pd_site3_unit3(
        &mut self,
    ) -> crate::FieldWriter<'_, COMB_PD_SITE3_UNIT3_VT0_CONF2_SPEC, 2> {
        <crate::FieldWriter<'_, COMB_PD_SITE3_UNIT3_VT0_CONF2_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`COMB_PD_SITE3_UNIT3_VT0_CONF2` register"]
pub struct COMB_PD_SITE3_UNIT3_VT0_CONF2_SPEC;
unsafe impl crate::RegisterSpec for COMB_PD_SITE3_UNIT3_VT0_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
