#[doc = "Register `L1_CACHE_OBJECT_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_OBJECT_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to set L1-ICache0 tag memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache0_tag_object(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to set L1-ICache1 tag memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache1_tag_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_tag_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_tag_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to set the L1 cache tag memory as an object.\\\\ 0: Not set\\\\ 1: Set\\\\ This field should be one-hot with the other fields inside this register.\\\\"]
    #[inline(always)]
    pub fn l1_cache_tag_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to set L1-ICache0 data memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache0_mem_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to set L1-ICache1 data memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache1_mem_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_mem_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_mem_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether to set the L1 cache data memory as an object. \\\\ 0: Not set\\\\ 1: Set\\\\ This field should be one-hot with the other fields inside this register. \\\\"]
    #[inline(always)]
    pub fn l1_cache_mem_object(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to set L1-ICache0 tag memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache0_tag_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to set L1-ICache1 tag memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache1_tag_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_tag_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_tag_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to set the L1 cache tag memory as an object.\\\\ 0: Not set\\\\ 1: Set\\\\ This field should be one-hot with the other fields inside this register.\\\\"]
    #[inline(always)]
    pub fn l1_cache_tag_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - Set this bit to set L1-ICache0 data memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache0_mem_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to set L1-ICache1 data memory as object. This bit should be onehot with the others fields inside this register."]
    #[inline(always)]
    pub fn l1_icache1_mem_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_mem_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_mem_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether to set the L1 cache data memory as an object. \\\\ 0: Not set\\\\ 1: Set\\\\ This field should be one-hot with the other fields inside this register. \\\\"]
    #[inline(always)]
    pub fn l1_cache_mem_object(&mut self) -> crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_OBJECT_CTRL_SPEC>>::new(self, 10)
    }
}
#[doc = "`L1_CACHE_OBJECT_CTRL` register"]
pub struct L1_CACHE_OBJECT_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_OBJECT_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
