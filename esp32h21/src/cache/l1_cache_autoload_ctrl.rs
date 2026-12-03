#[doc = "Register `L1_CACHE_AUTOLOAD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_AUTOLOAD_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents whether the autoloading operation in the L1 cache is finished.\\\\ 0: Not finished\\\\ 1: Finished\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures the direction of the autoloading operation in the L1 cache.\\\\ 0: Ascending\\\\ 1: Descending\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Configures the trigger mode of the autoloading operation in the L1 cache.\\\\ 0/3: Triggered by misses\\\\ 1: Triggered by hits\\\\ 2: Triggered by misses or hits\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_trigger_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 8 - Configures whether to enable Section 0 for the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_sct0_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether to enable Section 1 for the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_sct1_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The bit is used to enable the third section for autoload operation on L1-Cache."]
    #[inline(always)]
    pub fn l1_cache_autoload_sct2_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The bit is used to enable the fourth section for autoload operation on L1-Cache."]
    #[inline(always)]
    pub fn l1_cache_autoload_sct3_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15 - The bit is used to set the gid of l1 Cache autoload."]
    #[inline(always)]
    pub fn l1_cache_autoload_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configures the direction of the autoloading operation in the L1 cache.\\\\ 0: Ascending\\\\ 1: Descending\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_order(&mut self) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - Configures the trigger mode of the autoloading operation in the L1 cache.\\\\ 0/3: Triggered by misses\\\\ 1: Triggered by hits\\\\ 2: Triggered by misses or hits\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_trigger_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 8 - Configures whether to enable Section 0 for the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_sct0_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether to enable Section 1 for the autoloading operation in the L1 cache.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_cache_autoload_sct1_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The bit is used to enable the third section for autoload operation on L1-Cache."]
    #[inline(always)]
    pub fn l1_cache_autoload_sct2_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The bit is used to enable the fourth section for autoload operation on L1-Cache."]
    #[inline(always)]
    pub fn l1_cache_autoload_sct3_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:15 - The bit is used to set the gid of l1 Cache autoload."]
    #[inline(always)]
    pub fn l1_cache_autoload_rgid(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, L1_CACHE_AUTOLOAD_CTRL_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`L1_CACHE_AUTOLOAD_CTRL` register"]
pub struct L1_CACHE_AUTOLOAD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_AUTOLOAD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
