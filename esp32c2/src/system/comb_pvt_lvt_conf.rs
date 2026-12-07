#[doc = "Register `COMB_PVT_LVT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COMB_PVT_LVT_CONF` writer"]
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
    #[doc = "Bits 0:5 - reg_comb_path_len_lvt"]
    #[inline(always)]
    pub fn comb_path_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 7 - reg_comb_pvt_monitor_en_lvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - reg_comb_path_len_lvt"]
    #[inline(always)]
    pub fn comb_path_len(&mut self) -> crate::FieldWriter<'_, COMB_PVT_LVT_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, COMB_PVT_LVT_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6 - reg_comb_err_cnt_clr_lvt"]
    #[inline(always)]
    pub fn comb_err_cnt_clr(&mut self) -> crate::BitWriter<'_, COMB_PVT_LVT_CONF_SPEC> {
        <crate::BitWriter<'_, COMB_PVT_LVT_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - reg_comb_pvt_monitor_en_lvt"]
    #[inline(always)]
    pub fn comb_pvt_monitor_en(&mut self) -> crate::BitWriter<'_, COMB_PVT_LVT_CONF_SPEC> {
        <crate::BitWriter<'_, COMB_PVT_LVT_CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`COMB_PVT_LVT_CONF` register"]
pub struct COMB_PVT_LVT_CONF_SPEC;
unsafe impl crate::RegisterSpec for COMB_PVT_LVT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
