#[doc = "Register `OUT_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_LINK` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: the transmit descriptor’s FSM is in idle state. 0: the transmit descriptor’s FSM is working.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUTLINK_PARK {
    #[doc = "0: The transmit descriptor’s FSM is working."]
    Working = 0,
    #[doc = "1: The transmit descriptor’s FSM is in idle state"]
    Idle    = 1,
}
impl From<OUTLINK_PARK> for bool {
    #[inline(always)]
    fn from(variant: OUTLINK_PARK) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUTLINK_PARK> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUTLINK_PARK {
        match self.bits {
            false => OUTLINK_PARK::Working,
            true => OUTLINK_PARK::Idle,
        }
    }
    #[doc = "The transmit descriptor’s FSM is working."]
    #[inline(always)]
    pub fn is_working(&self) -> bool {
        *self == OUTLINK_PARK::Working
    }
    #[doc = "The transmit descriptor’s FSM is in idle state"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == OUTLINK_PARK::Idle
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUTLINK_PARK>
where
    REG: crate::RegisterSpec,
{
    #[doc = "The transmit descriptor’s FSM is working."]
    #[inline(always)]
    pub fn working(self) -> &'a mut REG::W {
        self.variant(OUTLINK_PARK::Working)
    }
    #[doc = "The transmit descriptor’s FSM is in idle state"]
    #[inline(always)]
    pub fn idle(self) -> &'a mut REG::W {
        self.variant(OUTLINK_PARK::Idle)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first transmit descriptor’s address."]
    #[inline(always)]
    pub fn outlink_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 28 - Set this bit to stop DMA from reading transmit descriptors after finishing the current data transaction."]
    #[inline(always)]
    pub fn outlink_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to start a new transmit descriptor."]
    #[inline(always)]
    pub fn outlink_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to restart the transmit descriptor from the last address."]
    #[inline(always)]
    pub fn outlink_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1: the transmit descriptor’s FSM is in idle state. 0: the transmit descriptor’s FSM is working."]
    #[inline(always)]
    pub fn outlink_park(&self) -> crate::BitReader<OUTLINK_PARK> {
        <crate::BitReader<OUTLINK_PARK>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first transmit descriptor’s address."]
    #[inline(always)]
    pub fn outlink_addr(&mut self) -> crate::FieldWriter<'_, OUT_LINK_SPEC, 20, u32> {
        <crate::FieldWriter<'_, OUT_LINK_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 28 - Set this bit to stop DMA from reading transmit descriptors after finishing the current data transaction."]
    #[inline(always)]
    pub fn outlink_stop(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to start a new transmit descriptor."]
    #[inline(always)]
    pub fn outlink_start(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to restart the transmit descriptor from the last address."]
    #[inline(always)]
    pub fn outlink_restart(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC> {
        <crate::BitWriter<'_, OUT_LINK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1: the transmit descriptor’s FSM is in idle state. 0: the transmit descriptor’s FSM is working."]
    #[inline(always)]
    pub fn outlink_park(&mut self) -> crate::BitWriter<'_, OUT_LINK_SPEC, OUTLINK_PARK> {
        <crate::BitWriter<'_, OUT_LINK_SPEC, OUTLINK_PARK>>::new(self, 31)
    }
}
#[doc = "`OUT_LINK` register"]
pub struct OUT_LINK_SPEC;
unsafe impl crate::RegisterSpec for OUT_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
