#[doc = "Register `CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG` writer"]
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
    #[doc = "Bit 0 - Configure whether or not enable cpu trigger action.\\\\1: enable\\\\0:disable\\\\"]
    #[inline(always)]
    pub fn dm_trigger_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure whether or not enable trace cpu haverest, when enabeld, if cpu have reset, the encoder will output a packet to report the address of the last instruction, and upon reset deassertion, the encoder start again.\\\\1: enabeld\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn reset_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configure whether or not enable trace cpu is halted, when enabeld, if the cpu halted, the encoder will output a packet to report the address of the last instruction, and upon halted deassertion, the encoder start again.When disabled, encoder will not report the last address before halted and first address after halted, cpu halted information will not be tracked. \\\\1: enabeld\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn halt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configure whether or not enable stall cpu. When enabled, when the fifo almost full, the cpu will be stalled until the packets is able to write to fifo.\\\\1: enabled.\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn stall_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configure whether or not enable full-address mode.\\\\1: full address mode.\\\\0: delta address mode\\\\"]
    #[inline(always)]
    pub fn full_address(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configure whether or not enabel implicit exception mode. When enabled,, do not sent exception address, only exception cause in exception packets.\\\\1: enabled\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn implicit_except(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether or not enable cpu trigger action.\\\\1: enable\\\\0:disable\\\\"]
    #[inline(always)]
    pub fn dm_trigger_ena(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure whether or not enable trace cpu haverest, when enabeld, if cpu have reset, the encoder will output a packet to report the address of the last instruction, and upon reset deassertion, the encoder start again.\\\\1: enabeld\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn reset_ena(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configure whether or not enable trace cpu is halted, when enabeld, if the cpu halted, the encoder will output a packet to report the address of the last instruction, and upon halted deassertion, the encoder start again.When disabled, encoder will not report the last address before halted and first address after halted, cpu halted information will not be tracked. \\\\1: enabeld\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn halt_ena(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configure whether or not enable stall cpu. When enabled, when the fifo almost full, the cpu will be stalled until the packets is able to write to fifo.\\\\1: enabled.\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn stall_ena(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configure whether or not enable full-address mode.\\\\1: full address mode.\\\\0: delta address mode\\\\"]
    #[inline(always)]
    pub fn full_address(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configure whether or not enabel implicit exception mode. When enabled,, do not sent exception address, only exception cause in exception packets.\\\\1: enabled\\\\0: disabled\\\\"]
    #[inline(always)]
    pub fn implicit_except(&mut self) -> crate::BitWriter<'_, CONFIG_SPEC> {
        <crate::BitWriter<'_, CONFIG_SPEC>>::new(self, 5)
    }
}
#[doc = "`CONFIG` register"]
pub struct CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
