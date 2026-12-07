#[doc = "Register `L2_MEM_REFRESH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_MEM_REFRESH` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit0_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit1_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit2_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit3_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit4_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit5_refersh_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set 1 to reset l2mem_refresh_cnt"]
    #[inline(always)]
    pub fn reg_l2_mem_refersh_cnt_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit0_refresh_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit1_refresh_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit2_refresh_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit3_refresh_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit4_refresh_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit5_refresh_done(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit0_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit1_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit2_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit3_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit4_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_l2_mem_unit5_refersh_en(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set 1 to reset l2mem_refresh_cnt"]
    #[inline(always)]
    pub fn reg_l2_mem_refersh_cnt_reset(&mut self) -> crate::BitWriter<'_, L2_MEM_REFRESH_SPEC> {
        <crate::BitWriter<'_, L2_MEM_REFRESH_SPEC>>::new(self, 6)
    }
}
#[doc = "`L2_MEM_REFRESH` register"]
pub struct L2_MEM_REFRESH_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_REFRESH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x40;
}
