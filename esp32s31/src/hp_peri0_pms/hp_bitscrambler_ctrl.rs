#[doc = "Register `HP_BITSCRAMBLER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_BITSCRAMBLER_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures hp_bitscrambler registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures hp_bitscrambler registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures hp_bitscrambler registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures hp_bitscrambler registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures hp_bitscrambler registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures hp_bitscrambler registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures hp_bitscrambler registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures hp_bitscrambler registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_hp_bitscrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set 1 to lock hp_bitscrambler peri_apm configuration"]
    #[inline(always)]
    pub fn hp_bitscrambler_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures hp_bitscrambler registers read permission in tee mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_tee_hp_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures hp_bitscrambler registers read permission in ree0 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree0_hp_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures hp_bitscrambler registers read permission in ree1 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree1_hp_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures hp_bitscrambler registers read permission in ree2 mode.\\\\ 0: can not be read \\\\ 1: can be read \\\\"]
    #[inline(always)]
    pub fn read_ree2_hp_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures hp_bitscrambler registers write permission in tee mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_tee_hp_bitscrambler(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures hp_bitscrambler registers write permission in ree0 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree0_hp_bitscrambler(
        &mut self,
    ) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures hp_bitscrambler registers write permission in ree1 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree1_hp_bitscrambler(
        &mut self,
    ) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures hp_bitscrambler registers write permission in ree2 mode.\\\\ 0: can not be write \\\\ 1: can be write \\\\"]
    #[inline(always)]
    pub fn write_ree2_hp_bitscrambler(
        &mut self,
    ) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set 1 to lock hp_bitscrambler peri_apm configuration"]
    #[inline(always)]
    pub fn hp_bitscrambler_lock(&mut self) -> crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_BITSCRAMBLER_CTRL_SPEC>>::new(self, 8)
    }
}
#[doc = "`HP_BITSCRAMBLER_CTRL` register"]
pub struct HP_BITSCRAMBLER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_BITSCRAMBLER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
