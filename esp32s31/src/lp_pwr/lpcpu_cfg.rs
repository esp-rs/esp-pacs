#[doc = "Register `LPCPU_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPCPU_CFG` writer"]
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
    #[doc = "Bits 0:7 - stall wait timer for lpcpu during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_wait_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - 1: wait for stall rdy input during lpcpu power off sequence 0:do not wait for stall rdy during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_flag_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: enable lpcpu stall during lpcpu power off sequence 0: disable lpcpu stall during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 1: enable lpcpu reset during lpcpu power off sequence 0: disable lpcpu reset during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 1: validates lp cpu waiti rdy signal during lpcpu power off sequence 0: invalidates lp cpu waiti rdy signal during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_slp_waiti_flag_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - 1: enable interrupt bypass signal for lpcpu during lpcpu power off sequence 0: disable interrupt bypass signal for lpcpu during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_slp_bypass_intr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - stall wait timer for lpcpu during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_wait_timer(&mut self) -> crate::FieldWriter<'_, LPCPU_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, LPCPU_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - 1: wait for stall rdy input during lpcpu power off sequence 0:do not wait for stall rdy during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_flag_en(&mut self) -> crate::BitWriter<'_, LPCPU_CFG_SPEC> {
        <crate::BitWriter<'_, LPCPU_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: enable lpcpu stall during lpcpu power off sequence 0: disable lpcpu stall during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_stall_en(&mut self) -> crate::BitWriter<'_, LPCPU_CFG_SPEC> {
        <crate::BitWriter<'_, LPCPU_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - 1: enable lpcpu reset during lpcpu power off sequence 0: disable lpcpu reset during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_reset_en(&mut self) -> crate::BitWriter<'_, LPCPU_CFG_SPEC> {
        <crate::BitWriter<'_, LPCPU_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 1: validates lp cpu waiti rdy signal during lpcpu power off sequence 0: invalidates lp cpu waiti rdy signal during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_slp_waiti_flag_en(&mut self) -> crate::BitWriter<'_, LPCPU_CFG_SPEC> {
        <crate::BitWriter<'_, LPCPU_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - 1: enable interrupt bypass signal for lpcpu during lpcpu power off sequence 0: disable interrupt bypass signal for lpcpu during lpcpu power off sequence"]
    #[inline(always)]
    pub fn lpcpu_slp_bypass_intr_en(&mut self) -> crate::BitWriter<'_, LPCPU_CFG_SPEC> {
        <crate::BitWriter<'_, LPCPU_CFG_SPEC>>::new(self, 12)
    }
}
#[doc = "`LPCPU_CFG` register"]
pub struct LPCPU_CFG_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0700;
}
