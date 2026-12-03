#[doc = "Register `POWER_PD_LPPERI_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_PD_LPPERI_CNTL` writer"]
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
    pub fn force_lp_peri_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_no_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_no_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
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
    pub fn force_lp_peri_reset(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_iso(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_pu(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_no_reset(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_no_iso(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn force_lp_peri_pd(&mut self) -> crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_LPPERI_CNTL_SPEC>>::new(self, 5)
    }
}
#[doc = "`POWER_PD_LPPERI_CNTL` register"]
pub struct POWER_PD_LPPERI_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_LPPERI_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1c;
}
