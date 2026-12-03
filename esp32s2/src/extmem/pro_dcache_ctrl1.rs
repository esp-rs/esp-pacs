#[doc = "Register `PRO_DCACHE_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_DCACHE_CTRL1` writer"]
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
    #[doc = "Bit 0 - The bit is used to disable dbus0, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to disable dbus1, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to disable dbus2, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to disable dbus0, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus0(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to disable dbus1, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus1(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to disable dbus2, 0: enable, 1: disable"]
    #[inline(always)]
    pub fn pro_dcache_mask_bus2(&mut self) -> crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_DCACHE_CTRL1_SPEC>>::new(self, 2)
    }
}
#[doc = "`PRO_DCACHE_CTRL1` register"]
pub struct PRO_DCACHE_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for PRO_DCACHE_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
