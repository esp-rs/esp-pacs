#[doc = "Register `IN_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_LINK` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: the receive descriptor’s FSM is in idle state. 0: the receive descriptor’s FSM is working.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum INLINK_PARK {
    #[doc = "0: The receive descriptor’s FSM is working."]
    Working = 0,
    #[doc = "1: The receive descriptor’s FSM is in idle state"]
    Idle    = 1,
}
impl From<INLINK_PARK> for bool {
    #[inline(always)]
    fn from(variant: INLINK_PARK) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<INLINK_PARK> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> INLINK_PARK {
        match self.bits {
            false => INLINK_PARK::Working,
            true => INLINK_PARK::Idle,
        }
    }
    #[doc = "The receive descriptor’s FSM is working."]
    #[inline(always)]
    pub fn is_working(&self) -> bool {
        *self == INLINK_PARK::Working
    }
    #[doc = "The receive descriptor’s FSM is in idle state"]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == INLINK_PARK::Idle
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, INLINK_PARK>
where
    REG: crate::RegisterSpec,
{
    #[doc = "The receive descriptor’s FSM is working."]
    #[inline(always)]
    pub fn working(self) -> &'a mut REG::W {
        self.variant(INLINK_PARK::Working)
    }
    #[doc = "The receive descriptor’s FSM is in idle state"]
    #[inline(always)]
    pub fn idle(self) -> &'a mut REG::W {
        self.variant(INLINK_PARK::Idle)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first receive descriptor’s address."]
    #[inline(always)]
    pub fn inlink_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 28 - Set this bit to stop DMA from reading receive descriptors after finishing the current data transaction."]
    #[inline(always)]
    pub fn inlink_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to enable DMA to read receive descriptor."]
    #[inline(always)]
    pub fn inlink_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to restart new receive descriptors."]
    #[inline(always)]
    pub fn inlink_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1: the receive descriptor’s FSM is in idle state. 0: the receive descriptor’s FSM is working."]
    #[inline(always)]
    pub fn inlink_park(&self) -> crate::BitReader<INLINK_PARK> {
        <crate::BitReader<INLINK_PARK>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first receive descriptor’s address."]
    #[inline(always)]
    pub fn inlink_addr(&mut self) -> crate::FieldWriter<'_, IN_LINK_SPEC, 20, u32> {
        <crate::FieldWriter<'_, IN_LINK_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 28 - Set this bit to stop DMA from reading receive descriptors after finishing the current data transaction."]
    #[inline(always)]
    pub fn inlink_stop(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to enable DMA to read receive descriptor."]
    #[inline(always)]
    pub fn inlink_start(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to restart new receive descriptors."]
    #[inline(always)]
    pub fn inlink_restart(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC> {
        <crate::BitWriter<'_, IN_LINK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 1: the receive descriptor’s FSM is in idle state. 0: the receive descriptor’s FSM is working."]
    #[inline(always)]
    pub fn inlink_park(&mut self) -> crate::BitWriter<'_, IN_LINK_SPEC, INLINK_PARK> {
        <crate::BitWriter<'_, IN_LINK_SPEC, INLINK_PARK>>::new(self, 31)
    }
}
#[doc = "`IN_LINK` register"]
pub struct IN_LINK_SPEC;
unsafe impl crate::RegisterSpec for IN_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
