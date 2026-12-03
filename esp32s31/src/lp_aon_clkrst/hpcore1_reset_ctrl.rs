#[doc = "Register `HPCORE1_RESET_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPCORE1_RESET_CTRL` writer"]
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
    #[doc = "Bits 0:7 - reserved"]
    #[inline(always)]
    pub fn hpcore1_sw_stall_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14 - need_des"]
    #[inline(always)]
    pub fn hpcore1_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hpcore1_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn hpcore1_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - write 1 to enable lp_wdt reset hpcore1 feature, write 0 to disable lp_wdt reset hpcore1 feature"]
    #[inline(always)]
    pub fn hpcore1_enable_lp_wdt_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hpcore1_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn hpcore1_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - write 1 to enable hpcore1 lockup reset feature, write 0 to disable hpcore1 lockup reset feature"]
    #[inline(always)]
    pub fn hpcore1_lockup_reset_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - reserved"]
    #[inline(always)]
    pub fn hpcore1_sw_stall_code(&mut self) -> crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:14 - need_des"]
    #[inline(always)]
    pub fn hpcore1_stall_wait(&mut self) -> crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 7>>::new(self, 8)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn hpcore1_stall_en(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn hpcore1_reset_length(&mut self) -> crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, HPCORE1_RESET_CTRL_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 19 - write 1 to enable lp_wdt reset hpcore1 feature, write 0 to disable lp_wdt reset hpcore1 feature"]
    #[inline(always)]
    pub fn hpcore1_enable_lp_wdt_reset(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn hpcore1_sw_reset(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hpcore1_ocd_halt_on_reset(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 1'b1: boot from HP TCM ROM: 0x4FC00000 1'b0: boot from LP TCM RAM: 0x50108000"]
    #[inline(always)]
    pub fn hpcore1_stat_vector_sel(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - write 1 to enable hpcore1 lockup reset feature, write 0 to disable hpcore1 lockup reset feature"]
    #[inline(always)]
    pub fn hpcore1_lockup_reset_en(&mut self) -> crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, HPCORE1_RESET_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`HPCORE1_RESET_CTRL` register"]
pub struct HPCORE1_RESET_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HPCORE1_RESET_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4001_0000;
}
