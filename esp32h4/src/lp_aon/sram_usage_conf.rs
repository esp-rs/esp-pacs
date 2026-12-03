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
    #[doc = "Bit 0 - hp system memory is splited to 7 layers(Layer0 ~ Layer6) in total, this field is used to control the first layer(Layer0) usage. 0: cpu use hp-memory. 1: dcache use hp-mmory. By default, dcache is closed, and typically users can enable dcache after boot-loader, but before user's BIN start runing."]
    #[inline(always)]
    pub fn dcache_usage(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - hp system memory is splited to 7 layers(Layer0 ~ Layer6) in total, this field is used to control the last layer(Layer6) usage. 0: cpu use hp-memory. 1: icache1 use hp-mmory. \\\\ By default, icache1 is not disabled, and the last layer memory blongs to icache1. Typically users can set this bit to 0 to disable icache1 in boot-loader."]
    #[inline(always)]
    pub fn icache1_usage(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - hp system memory is splited to 7 layers(Layer0 ~ Layer6) in total, this field is used to control the first layer(Layer0) usage. 0: cpu use hp-memory. 1: dcache use hp-mmory. By default, dcache is closed, and typically users can enable dcache after boot-loader, but before user's BIN start runing."]
    #[inline(always)]
    pub fn dcache_usage(&mut self) -> crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC> {
        <crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - hp system memory is splited to 7 layers(Layer0 ~ Layer6) in total, this field is used to control the last layer(Layer6) usage. 0: cpu use hp-memory. 1: icache1 use hp-mmory. \\\\ By default, icache1 is not disabled, and the last layer memory blongs to icache1. Typically users can set this bit to 0 to disable icache1 in boot-loader."]
    #[inline(always)]
    pub fn icache1_usage(&mut self) -> crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC> {
        <crate::BitWriter<'_, SRAM_USAGE_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`SRAM_USAGE_CONF` register"]
pub struct SRAM_USAGE_CONF_SPEC;
unsafe impl crate::RegisterSpec for SRAM_USAGE_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
