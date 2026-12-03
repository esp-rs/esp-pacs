#[doc = "Register `CPU_WAITI_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_WAITI_CTRL0` writer"]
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
    #[doc = "Bit 0 - Configures whether cpu core0 waiti signal can control clock gate. If both core0 and core1 waiti_icg_en is 1, then only when core0 and core1 all in waiti will close related clock"]
    #[inline(always)]
    pub fn core0_waiti_icg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether cpu core1 waiti signal can control clock gate. If both core0 and core1 waiti_icg_en is 1, then only when core0 and core1 all in waiti will close related clock"]
    #[inline(always)]
    pub fn core1_waiti_icg_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether cpu core0 waiti signal can control clock gate. If both core0 and core1 waiti_icg_en is 1, then only when core0 and core1 all in waiti will close related clock"]
    #[inline(always)]
    pub fn core0_waiti_icg_en(&mut self) -> crate::BitWriter<'_, CPU_WAITI_CTRL0_SPEC> {
        <crate::BitWriter<'_, CPU_WAITI_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether cpu core1 waiti signal can control clock gate. If both core0 and core1 waiti_icg_en is 1, then only when core0 and core1 all in waiti will close related clock"]
    #[inline(always)]
    pub fn core1_waiti_icg_en(&mut self) -> crate::BitWriter<'_, CPU_WAITI_CTRL0_SPEC> {
        <crate::BitWriter<'_, CPU_WAITI_CTRL0_SPEC>>::new(self, 1)
    }
}
#[doc = "`CPU_WAITI_CTRL0` register"]
pub struct CPU_WAITI_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for CPU_WAITI_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
