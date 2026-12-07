#[doc = "Register `L1_ICACHE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_ICACHE_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to disable IBUS0 to access icache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to disable IBUS1 to access icache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to disable IBUS2 to access ROM cache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether to disable IBUS3 to access ROM cache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn l1_icache_undef_op(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to disable IBUS0 to access icache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus0(&mut self) -> crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to disable IBUS1 to access icache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus1(&mut self) -> crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to disable IBUS2 to access ROM cache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus2(&mut self) -> crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether to disable IBUS3 to access ROM cache.\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn l1_icache_shut_ibus3(&mut self) -> crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 8:15 - Reserved"]
    #[inline(always)]
    pub fn l1_icache_undef_op(&mut self) -> crate::FieldWriter<'_, L1_ICACHE_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, L1_ICACHE_CTRL_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`L1_ICACHE_CTRL` register"]
pub struct L1_ICACHE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
