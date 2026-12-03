#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1’b1: Force clock on for register. 1’b0: Support clock only when application writes registers.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLK_EN {
    #[doc = "0: Support clock only when application writes registers"]
    OnWrite = 0,
    #[doc = "1: Force clock on for register"]
    Force   = 1,
}
impl From<CLK_EN> for bool {
    #[inline(always)]
    fn from(variant: CLK_EN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CLK_EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_EN {
        match self.bits {
            false => CLK_EN::OnWrite,
            true => CLK_EN::Force,
        }
    }
    #[doc = "Support clock only when application writes registers"]
    #[inline(always)]
    pub fn is_on_write(&self) -> bool {
        *self == CLK_EN::OnWrite
    }
    #[doc = "Force clock on for register"]
    #[inline(always)]
    pub fn is_force(&self) -> bool {
        *self == CLK_EN::Force
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CLK_EN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Support clock only when application writes registers"]
    #[inline(always)]
    pub fn on_write(self) -> &'a mut REG::W {
        self.variant(CLK_EN::OnWrite)
    }
    #[doc = "Force clock on for register"]
    #[inline(always)]
    pub fn force(self) -> &'a mut REG::W {
        self.variant(CLK_EN::Force)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to reset in DMA FSM."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out DMA FSM."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset in_cmd FIFO and out_cmd FIFO."]
    #[inline(always)]
    pub fn cmdfifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset data in RX FIFO."]
    #[inline(always)]
    pub fn fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This is used to configure the owner bit in transmit descriptor. This is effective only when you set OUT_AUTO_WRBACK."]
    #[inline(always)]
    pub fn out_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This is used to configure the owner bit in receive descriptor."]
    #[inline(always)]
    pub fn in_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This bit is used to write back out descriptor when hardware has already used this descriptor."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to enable owner bit check in descriptor."]
    #[inline(always)]
    pub fn check_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 31 - 1’b1: Force clock on for register. 1’b0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader<CLK_EN> {
        <crate::BitReader<CLK_EN>>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to reset in DMA FSM."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to reset out DMA FSM."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset in_cmd FIFO and out_cmd FIFO."]
    #[inline(always)]
    pub fn cmdfifo_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset data in RX FIFO."]
    #[inline(always)]
    pub fn fifo_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - This is used to configure the owner bit in transmit descriptor. This is effective only when you set OUT_AUTO_WRBACK."]
    #[inline(always)]
    pub fn out_owner(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - This is used to configure the owner bit in receive descriptor."]
    #[inline(always)]
    pub fn in_owner(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - This bit is used to write back out descriptor when hardware has already used this descriptor."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to enable owner bit check in descriptor."]
    #[inline(always)]
    pub fn check_owner(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 31 - 1’b1: Force clock on for register. 1’b0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC, CLK_EN> {
        <crate::BitWriter<'_, CONF_SPEC, CLK_EN>>::new(self, 31)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
