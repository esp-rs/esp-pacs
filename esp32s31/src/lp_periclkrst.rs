#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn cpu_ctrl(self) -> CPU_CTRL {
        unsafe { <CPU_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn rom_ctrl(self) -> ROM_CTRL {
        unsafe { <ROM_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn ram_ctrl(self) -> RAM_CTRL {
        unsafe { <RAM_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn uart_ctrl(self) -> UART_CTRL {
        unsafe { <UART_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn i2c_ctrl(self) -> I2C_CTRL {
        unsafe { <I2C_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn i2cmst_ctrl(self) -> I2CMST_CTRL {
        unsafe { <I2CMST_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn spi_ctrl(self) -> SPI_CTRL {
        unsafe { <SPI_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn adc_ctrl(self) -> ADC_CTRL {
        unsafe { <ADC_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn efuse_ctrl(self) -> EFUSE_CTRL {
        unsafe { <EFUSE_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn intr_ctrl(self) -> INTR_CTRL {
        unsafe { <INTR_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn touch_ctrl(self) -> TOUCH_CTRL {
        unsafe { <TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn tsens_ctrl(self) -> TSENS_CTRL {
        unsafe { <TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn iomux_ctrl(self) -> IOMUX_CTRL {
        unsafe { <IOMUX_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn mailbox(self) -> MAILBOX {
        unsafe { <MAILBOX>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn rng_ctrl(self) -> RNG_CTRL {
        unsafe { <RNG_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn uart_misc_ctrl(self) -> UART_MISC_CTRL {
        unsafe { <UART_MISC_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn cpu(self) -> CPU {
        unsafe { <CPU>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn ahb_dma_ctrl(self) -> AHB_DMA_CTRL {
        unsafe { <AHB_DMA_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn dac_ctrl(self) -> DAC_CTRL {
        unsafe { <DAC_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn dm_ctrl(self) -> DM_CTRL {
        unsafe { <DM_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](cpu_ctrl::R), [`W`](cpu_ctrl::W)."]
pub type CPU_CTRL = crate::Reg<cpu_ctrl::CPU_CTRL_SPEC>;
#[doc = "need_des"]
pub mod cpu_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](rom_ctrl::R), [`W`](rom_ctrl::W)."]
pub type ROM_CTRL = crate::Reg<rom_ctrl::ROM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod rom_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](ram_ctrl::R), [`W`](ram_ctrl::W)."]
pub type RAM_CTRL = crate::Reg<ram_ctrl::RAM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod ram_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](uart_ctrl::R), [`W`](uart_ctrl::W)."]
pub type UART_CTRL = crate::Reg<uart_ctrl::UART_CTRL_SPEC>;
#[doc = "need_des"]
pub mod uart_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](i2c_ctrl::R), [`W`](i2c_ctrl::W)."]
pub type I2C_CTRL = crate::Reg<i2c_ctrl::I2C_CTRL_SPEC>;
#[doc = "need_des"]
pub mod i2c_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](i2cmst_ctrl::R), [`W`](i2cmst_ctrl::W)."]
pub type I2CMST_CTRL = crate::Reg<i2cmst_ctrl::I2CMST_CTRL_SPEC>;
#[doc = "need_des"]
pub mod i2cmst_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](spi_ctrl::R), [`W`](spi_ctrl::W)."]
pub type SPI_CTRL = crate::Reg<spi_ctrl::SPI_CTRL_SPEC>;
#[doc = "need_des"]
pub mod spi_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0004`. Fields: [`R`](adc_ctrl::R), [`W`](adc_ctrl::W)."]
pub type ADC_CTRL = crate::Reg<adc_ctrl::ADC_CTRL_SPEC>;
#[doc = "need_des"]
pub mod adc_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](efuse_ctrl::R), [`W`](efuse_ctrl::W)."]
pub type EFUSE_CTRL = crate::Reg<efuse_ctrl::EFUSE_CTRL_SPEC>;
#[doc = "need_des"]
pub mod efuse_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](intr_ctrl::R), [`W`](intr_ctrl::W)."]
pub type INTR_CTRL = crate::Reg<intr_ctrl::INTR_CTRL_SPEC>;
#[doc = "need_des"]
pub mod intr_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](touch_ctrl::R), [`W`](touch_ctrl::W)."]
pub type TOUCH_CTRL = crate::Reg<touch_ctrl::TOUCH_CTRL_SPEC>;
#[doc = "need_des"]
pub mod touch_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](tsens_ctrl::R), [`W`](tsens_ctrl::W)."]
pub type TSENS_CTRL = crate::Reg<tsens_ctrl::TSENS_CTRL_SPEC>;
#[doc = "need_des"]
pub mod tsens_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](iomux_ctrl::R), [`W`](iomux_ctrl::W)."]
pub type IOMUX_CTRL = crate::Reg<iomux_ctrl::IOMUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod iomux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mailbox::R), [`W`](mailbox::W)."]
pub type MAILBOX = crate::Reg<mailbox::MAILBOX_SPEC>;
#[doc = "need_des"]
pub mod mailbox;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](rng_ctrl::R), [`W`](rng_ctrl::W)."]
pub type RNG_CTRL = crate::Reg<rng_ctrl::RNG_CTRL_SPEC>;
#[doc = "need_des"]
pub mod rng_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](uart_misc_ctrl::R), [`W`](uart_misc_ctrl::W)."]
pub type UART_MISC_CTRL = crate::Reg<uart_misc_ctrl::UART_MISC_CTRL_SPEC>;
#[doc = "need_des"]
pub mod uart_misc_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](cpu::R), [`W`](cpu::W)."]
pub type CPU = crate::Reg<cpu::CPU_SPEC>;
#[doc = "need_des"]
pub mod cpu;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_ctrl::R), [`W`](ahb_dma_ctrl::W)."]
pub type AHB_DMA_CTRL = crate::Reg<ahb_dma_ctrl::AHB_DMA_CTRL_SPEC>;
#[doc = "need_des"]
pub mod ahb_dma_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x04`. Fields: [`R`](dac_ctrl::R), [`W`](dac_ctrl::W)."]
pub type DAC_CTRL = crate::Reg<dac_ctrl::DAC_CTRL_SPEC>;
#[doc = "need_des"]
pub mod dac_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](dm_ctrl::R), [`W`](dm_ctrl::W)."]
pub type DM_CTRL = crate::Reg<dm_ctrl::DM_CTRL_SPEC>;
#[doc = "need_des"]
pub mod dm_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0250_9110`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
