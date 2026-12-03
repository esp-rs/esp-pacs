#[doc = "Register `L1_ICACHE0_AUTOLOAD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_ICACHE0_AUTOLOAD_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates whether the autoloading operation in icache0 has finished.\\\\1: Finished\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures the direction of the autoloading operation in icache0.\\\\1: Descending\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Configures the trigger mode of the autoloading operation in icache0.\\\\2: Triggered by cache miss or hit\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_trigger_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 8 - Configures whether to enable Section 0 for the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_sct0_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether to enable Section 1 for the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_sct1_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:13 - Configures the gid of l1 icache0 autoload."]
    #[inline(always)]
    pub fn l1_icache0_autoload_rgid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configures the direction of the autoloading operation in icache0.\\\\1: Descending\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_order(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - Configures the trigger mode of the autoloading operation in icache0.\\\\2: Triggered by cache miss or hit\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_trigger_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 8 - Configures whether to enable Section 0 for the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_sct0_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether to enable Section 1 for the autoloading operation in icache0.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_icache0_autoload_sct1_ena(
        &mut self,
    ) -> crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:13 - Configures the gid of l1 icache0 autoload."]
    #[inline(always)]
    pub fn l1_icache0_autoload_rgid(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, L1_ICACHE0_AUTOLOAD_CTRL_SPEC, 4>>::new(self, 10)
    }
}
#[doc = "`L1_ICACHE0_AUTOLOAD_CTRL` register"]
pub struct L1_ICACHE0_AUTOLOAD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE0_AUTOLOAD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
