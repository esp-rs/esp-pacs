#[doc = "Register `PRO_DRAM0_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_DRAM0_3` writer"]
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
    #[doc = "Bit 0 - The clear signal for DBUS0 access interrupt."]
    #[inline(always)]
    pub fn pro_dram0_ilg_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The enable signal for DBUS0 access interrupt."]
    #[inline(always)]
    pub fn pro_dram0_ilg_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - DBUS0 access interrupt signal."]
    #[inline(always)]
    pub fn pro_dram0_ilg_intr(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The clear signal for DBUS0 access interrupt."]
    #[inline(always)]
    pub fn pro_dram0_ilg_clr(&mut self) -> crate::BitWriter<'_, PRO_DRAM0_3_SPEC> {
        <crate::BitWriter<'_, PRO_DRAM0_3_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The enable signal for DBUS0 access interrupt."]
    #[inline(always)]
    pub fn pro_dram0_ilg_en(&mut self) -> crate::BitWriter<'_, PRO_DRAM0_3_SPEC> {
        <crate::BitWriter<'_, PRO_DRAM0_3_SPEC>>::new(self, 1)
    }
}
#[doc = "`PRO_DRAM0_3` register"]
pub struct PRO_DRAM0_3_SPEC;
unsafe impl crate::RegisterSpec for PRO_DRAM0_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
