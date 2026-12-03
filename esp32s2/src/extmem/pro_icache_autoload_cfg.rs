#[doc = "Register `PRO_ICACHE_AUTOLOAD_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_ICACHE_AUTOLOAD_CFG` writer"]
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
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn pro_icache_autoload_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Reserved."]
    #[inline(always)]
    pub fn pro_icache_autoload_step(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - The bits are used to configure the direction of conditional pre-load operation. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn pro_icache_autoload_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - The bits are used to configure trigger conditions for conditional pre-load. 0/3: cache miss, 1: cache hit, 2: both cache miss and hit."]
    #[inline(always)]
    pub fn pro_icache_autoload_rqst(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - The bits are used to configure the numbers of the cache block for the issuing conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - The bits are used to enable the second section for conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct0_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The bits are used to enable the first section for conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct1_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn pro_icache_autoload_mode(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC> {
        <crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - Reserved."]
    #[inline(always)]
    pub fn pro_icache_autoload_step(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bit 3 - The bits are used to configure the direction of conditional pre-load operation. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn pro_icache_autoload_order(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC> {
        <crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - The bits are used to configure trigger conditions for conditional pre-load. 0/3: cache miss, 1: cache hit, 2: both cache miss and hit."]
    #[inline(always)]
    pub fn pro_icache_autoload_rqst(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - The bits are used to configure the numbers of the cache block for the issuing conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_size(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bit 8 - The bits are used to enable the second section for conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct0_ena(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC> {
        <crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The bits are used to enable the first section for conditional pre-load operation."]
    #[inline(always)]
    pub fn pro_icache_autoload_sct1_ena(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC> {
        <crate::BitWriter<'_, PRO_ICACHE_AUTOLOAD_CFG_SPEC>>::new(self, 9)
    }
}
#[doc = "`PRO_ICACHE_AUTOLOAD_CFG` register"]
pub struct PRO_ICACHE_AUTOLOAD_CFG_SPEC;
unsafe impl crate::RegisterSpec for PRO_ICACHE_AUTOLOAD_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
