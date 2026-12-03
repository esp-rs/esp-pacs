#[doc = "Register `SRAM_USAGE_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_USAGE_CONF` writer"]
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
    #[doc = "Bit 0 - reserved"]
    #[inline(always)]
    pub fn cache_usage(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 8:12 - 0: cpu use hp-memory. 1:mac-dump accessing hp-memory."]
    #[inline(always)]
    pub fn sram_usage(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bit 16 - Set this bit as 1 to add an offset (64KB) when mac-dump accessing hp-memory."]
    #[inline(always)]
    pub fn mac_dump_alloc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:12 - 0: cpu use hp-memory. 1:mac-dump accessing hp-memory."]
    #[inline(always)]
    pub fn sram_usage(&mut self) -> crate::FieldWriter<'_, SRAM_USAGE_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, SRAM_USAGE_CONF_SPEC, 5>>::new(self, 8)
    }
    #[doc = "Bit 16 - Set this bit as 1 to add an offset (64KB) when mac-dump accessing hp-memory."]
    #[inline(always)]
    pub fn mac_dump_alloc(&mut self) -> crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC> {
        <crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC>>::new(self, 16)
    }
}
#[doc = "`SRAM_USAGE_CONF` register"]
pub struct SRAM_USAGE_CONF_SPEC;
unsafe impl crate::RegisterSpec for SRAM_USAGE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
