#[doc = "Register `ICACHE_AUTOLOAD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICACHE_AUTOLOAD_CTRL` writer"]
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
    #[doc = "Bit 0 - The bits are used to enable the first section for autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_sct0_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bits are used to enable the second section for autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_sct1_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to enable and disable autoload operation. It is combined with icache_autoload_done. 1: enable, 0: disable."]
    #[inline(always)]
    pub fn icache_autoload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to indicate autoload operation is finished."]
    #[inline(always)]
    pub fn icache_autoload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bits are used to configure the direction of autoload. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn icache_autoload_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - The bits are used to configure trigger conditions for autoload. 0/3: cache miss, 1: cache hit, 2: both cache miss and hit."]
    #[inline(always)]
    pub fn icache_autoload_rqst(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:8 - The bits are used to configure the numbers of the cache block for the issuing autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bit 9 - The bit is used to clear autoload buffer in icache."]
    #[inline(always)]
    pub fn icache_autoload_buffer_clear(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bits are used to enable the first section for autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_sct0_ena(&mut self) -> crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bits are used to enable the second section for autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_sct1_ena(&mut self) -> crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to enable and disable autoload operation. It is combined with icache_autoload_done. 1: enable, 0: disable."]
    #[inline(always)]
    pub fn icache_autoload_ena(&mut self) -> crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - The bits are used to configure the direction of autoload. 1: descending, 0: ascending."]
    #[inline(always)]
    pub fn icache_autoload_order(&mut self) -> crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - The bits are used to configure trigger conditions for autoload. 0/3: cache miss, 1: cache hit, 2: both cache miss and hit."]
    #[inline(always)]
    pub fn icache_autoload_rqst(&mut self) -> crate::FieldWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bits 7:8 - The bits are used to configure the numbers of the cache block for the issuing autoload operation."]
    #[inline(always)]
    pub fn icache_autoload_size(&mut self) -> crate::FieldWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bit 9 - The bit is used to clear autoload buffer in icache."]
    #[inline(always)]
    pub fn icache_autoload_buffer_clear(
        &mut self,
    ) -> crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, ICACHE_AUTOLOAD_CTRL_SPEC>>::new(self, 9)
    }
}
#[doc = "`ICACHE_AUTOLOAD_CTRL` register"]
pub struct ICACHE_AUTOLOAD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ICACHE_AUTOLOAD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
