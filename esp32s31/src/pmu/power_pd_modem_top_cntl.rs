#[doc = "Register `POWER_PD_MODEM_TOP_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_PD_MODEM_TOP_CNTL` writer"]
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
    pub fn force_modem_top_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_no_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_no_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:10 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_pd_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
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
    pub fn force_modem_top_reset(&mut self) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_iso(&mut self) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_pu(&mut self) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_no_reset(
        &mut self,
    ) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_no_iso(&mut self) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn force_modem_top_pd(&mut self) -> crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC> {
        <crate::BitWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:10 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_mask(&mut self) -> crate::FieldWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC, 5>>::new(self, 6)
    }
    #[doc = "Bits 27:31 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_pd_mask(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC, 5> {
        <crate::FieldWriter<'_, POWER_PD_MODEM_TOP_CNTL_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`POWER_PD_MODEM_TOP_CNTL` register"]
pub struct POWER_PD_MODEM_TOP_CNTL_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_MODEM_TOP_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1c;
}
