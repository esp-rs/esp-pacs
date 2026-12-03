#[doc = "Register `PRO_BOOT_LOCATION_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_BOOT_LOCATION_1` writer"]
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
    #[doc = "Bit 0 - If set to 1, enable boot remap function."]
    #[inline(always)]
    pub fn pro_boot_remap(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - If set to 1, enable boot remap function."]
    #[inline(always)]
    pub fn pro_boot_remap(&mut self) -> crate::BitWriter<'_, PRO_BOOT_LOCATION_1_SPEC> {
        <crate::BitWriter<'_, PRO_BOOT_LOCATION_1_SPEC>>::new(self, 0)
    }
}
#[doc = "`PRO_BOOT_LOCATION_1` register"]
pub struct PRO_BOOT_LOCATION_1_SPEC;
unsafe impl crate::RegisterSpec for PRO_BOOT_LOCATION_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
