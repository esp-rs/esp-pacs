#[doc = "Register `DISCHARGE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DISCHARGE` writer"]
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
    #[doc = "Bit 0 - Set this bit to discharge ldo flash."]
    #[inline(always)]
    pub fn ldo_flash_discharge(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_iso_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_discharge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to discharge ldo flash."]
    #[inline(always)]
    pub fn ldo_flash_discharge(&mut self) -> crate::BitWriter<'_, DISCHARGE_SPEC> {
        <crate::BitWriter<'_, DISCHARGE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_iso_en(&mut self) -> crate::BitWriter<'_, DISCHARGE_SPEC> {
        <crate::BitWriter<'_, DISCHARGE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_xpd(&mut self) -> crate::BitWriter<'_, DISCHARGE_SPEC> {
        <crate::BitWriter<'_, DISCHARGE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to discharge lp puf mem."]
    #[inline(always)]
    pub fn lp_puf_mem_discharge(&mut self) -> crate::BitWriter<'_, DISCHARGE_SPEC> {
        <crate::BitWriter<'_, DISCHARGE_SPEC>>::new(self, 3)
    }
}
#[doc = "`DISCHARGE` register"]
pub struct DISCHARGE_SPEC;
unsafe impl crate::RegisterSpec for DISCHARGE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
