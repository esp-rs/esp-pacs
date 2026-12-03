#[doc = "Register `L2_MEM_L2_RAM_ECC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_MEM_L2_RAM_ECC` writer"]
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
    pub fn reg_l2_ram_unit0_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit1_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit2_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit3_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit4_ecc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit5_ecc_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit0_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit1_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit2_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit3_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit4_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_l2_ram_unit5_ecc_en(&mut self) -> crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC> {
        <crate::BitWriter<'_, L2_MEM_L2_RAM_ECC_SPEC>>::new(self, 5)
    }
}
#[doc = "`L2_MEM_L2_RAM_ECC` register"]
pub struct L2_MEM_L2_RAM_ECC_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_L2_RAM_ECC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
