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
    #[doc = "0x00..0x80 - TEE mode control register"]
    #[inline(always)]
    pub const fn m_mode_ctrl(self, n: usize) -> M_MODE_CTRL {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <M_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x80 - TEE mode control register"]
    #[inline(always)]
    pub fn m_mode_ctrl_iter(self) -> crate::ArrayIter<M_MODE_CTRL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 32) }
    }
    #[doc = "0x80 - gpspi0 read/write control register"]
    #[inline(always)]
    pub const fn gpspi0_ctrl(self) -> GPSPI0_CTRL {
        unsafe { <GPSPI0_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - gpspi1 read/write control register"]
    #[inline(always)]
    pub const fn gpspi1_ctrl(self) -> GPSPI1_CTRL {
        unsafe { <GPSPI1_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - uart0 read/write control register"]
    #[inline(always)]
    pub const fn uart0_ctrl(self) -> UART0_CTRL {
        unsafe { <UART0_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - uart1 read/write control register"]
    #[inline(always)]
    pub const fn uart1_ctrl(self) -> UART1_CTRL {
        unsafe { <UART1_CTRL>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - uhci read/write control register"]
    #[inline(always)]
    pub const fn uhci_ctrl(self) -> UHCI_CTRL {
        unsafe { <UHCI_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - i2c0 read/write control register"]
    #[inline(always)]
    pub const fn i2c0_ctrl(self) -> I2C0_CTRL {
        unsafe { <I2C0_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - i2c1 read/write control register"]
    #[inline(always)]
    pub const fn i2c1_ctrl(self) -> I2C1_CTRL {
        unsafe { <I2C1_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - i2s read/write control register"]
    #[inline(always)]
    pub const fn i2s_ctrl(self) -> I2S_CTRL {
        unsafe { <I2S_CTRL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - parl_io read/write control register"]
    #[inline(always)]
    pub const fn parl_io_ctrl(self) -> PARL_IO_CTRL {
        unsafe { <PARL_IO_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - pwm0 read/write control register"]
    #[inline(always)]
    pub const fn pwm0_ctrl(self) -> PWM0_CTRL {
        unsafe { <PWM0_CTRL>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - pwm1 read/write control register"]
    #[inline(always)]
    pub const fn pwm1_ctrl(self) -> PWM1_CTRL {
        unsafe { <PWM1_CTRL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - ledc read/write control register"]
    #[inline(always)]
    pub const fn ledc_ctrl(self) -> LEDC_CTRL {
        unsafe { <LEDC_CTRL>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - can read/write control register"]
    #[inline(always)]
    pub const fn can_ctrl(self) -> CAN_CTRL {
        unsafe { <CAN_CTRL>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - usb_serial_jtag read/write control register"]
    #[inline(always)]
    pub const fn usb_serial_jtag_ctrl(self) -> USB_SERIAL_JTAG_CTRL {
        unsafe { <USB_SERIAL_JTAG_CTRL>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - rmt read/write control register"]
    #[inline(always)]
    pub const fn rmt_ctrl(self) -> RMT_CTRL {
        unsafe { <RMT_CTRL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - gdma read/write control register"]
    #[inline(always)]
    pub const fn gdma_ctrl(self) -> GDMA_CTRL {
        unsafe { <GDMA_CTRL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - regdma read/write control register"]
    #[inline(always)]
    pub const fn regdma_ctrl(self) -> REGDMA_CTRL {
        unsafe { <REGDMA_CTRL>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - etm read/write control register"]
    #[inline(always)]
    pub const fn etm_ctrl(self) -> ETM_CTRL {
        unsafe { <ETM_CTRL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - intmtx_core0 read/write control register"]
    #[inline(always)]
    pub const fn intmtx_core0_ctrl(self) -> INTMTX_CORE0_CTRL {
        unsafe { <INTMTX_CORE0_CTRL>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - intmtx_core1 read/write control register"]
    #[inline(always)]
    pub const fn intmtx_core1_ctrl(self) -> INTMTX_CORE1_CTRL {
        unsafe { <INTMTX_CORE1_CTRL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - apb_adc read/write control register"]
    #[inline(always)]
    pub const fn apb_adc_ctrl(self) -> APB_ADC_CTRL {
        unsafe { <APB_ADC_CTRL>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - timergroup0 read/write control register"]
    #[inline(always)]
    pub const fn timergroup0_ctrl(self) -> TIMERGROUP0_CTRL {
        unsafe { <TIMERGROUP0_CTRL>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - timergroup1 read/write control register"]
    #[inline(always)]
    pub const fn timergroup1_ctrl(self) -> TIMERGROUP1_CTRL {
        unsafe { <TIMERGROUP1_CTRL>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - systimer read/write control register"]
    #[inline(always)]
    pub const fn systimer_ctrl(self) -> SYSTIMER_CTRL {
        unsafe { <SYSTIMER_CTRL>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - misc read/write control register"]
    #[inline(always)]
    pub const fn misc_ctrl(self) -> MISC_CTRL {
        unsafe { <MISC_CTRL>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - src read/write control register"]
    #[inline(always)]
    pub const fn src_ctrl(self) -> SRC_CTRL {
        unsafe { <SRC_CTRL>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - usb_otg_fs_core read/write control register"]
    #[inline(always)]
    pub const fn usb_otg_fs_core_ctrl(self) -> USB_OTG_FS_CORE_CTRL {
        unsafe { <USB_OTG_FS_CORE_CTRL>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - usb_otg_fs_phy read/write control register"]
    #[inline(always)]
    pub const fn usb_otg_fs_phy_ctrl(self) -> USB_OTG_FS_PHY_CTRL {
        unsafe { <USB_OTG_FS_PHY_CTRL>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - pvt_monitor read/write control register"]
    #[inline(always)]
    pub const fn pvt_monitor_ctrl(self) -> PVT_MONITOR_CTRL {
        unsafe { <PVT_MONITOR_CTRL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - pcnt read/write control register"]
    #[inline(always)]
    pub const fn pcnt_ctrl(self) -> PCNT_CTRL {
        unsafe { <PCNT_CTRL>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - iomux read/write control register"]
    #[inline(always)]
    pub const fn iomux_ctrl(self) -> IOMUX_CTRL {
        unsafe { <IOMUX_CTRL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - psram_mem_monitor read/write control register"]
    #[inline(always)]
    pub const fn psram_mem_monitor_ctrl(self) -> PSRAM_MEM_MONITOR_CTRL {
        unsafe { <PSRAM_MEM_MONITOR_CTRL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - mem_acs_monitor read/write control register"]
    #[inline(always)]
    pub const fn mem_acs_monitor_ctrl(self) -> MEM_ACS_MONITOR_CTRL {
        unsafe { <MEM_ACS_MONITOR_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - hp_system_reg read/write control register"]
    #[inline(always)]
    pub const fn hp_system_reg_ctrl(self) -> HP_SYSTEM_REG_CTRL {
        unsafe { <HP_SYSTEM_REG_CTRL>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - pcr_reg read/write control register"]
    #[inline(always)]
    pub const fn pcr_reg_ctrl(self) -> PCR_REG_CTRL {
        unsafe { <PCR_REG_CTRL>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - mspi read/write control register"]
    #[inline(always)]
    pub const fn mspi_ctrl(self) -> MSPI_CTRL {
        unsafe { <MSPI_CTRL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - hp_apm read/write control register"]
    #[inline(always)]
    pub const fn hp_apm_ctrl(self) -> HP_APM_CTRL {
        unsafe { <HP_APM_CTRL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - hp_mem_apm read/write control register"]
    #[inline(always)]
    pub const fn hp_mem_apm_ctrl(self) -> HP_MEM_APM_CTRL {
        unsafe { <HP_MEM_APM_CTRL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - cpu_apm read/write control register"]
    #[inline(always)]
    pub const fn cpu_apm_ctrl(self) -> CPU_APM_CTRL {
        unsafe { <CPU_APM_CTRL>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - tee read/write control register"]
    #[inline(always)]
    pub const fn tee_ctrl(self) -> TEE_CTRL {
        unsafe { <TEE_CTRL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - crypt read/write control register"]
    #[inline(always)]
    pub const fn km_ctrl(self) -> KM_CTRL {
        unsafe { <KM_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - crypt read/write control register"]
    #[inline(always)]
    pub const fn crypt_ctrl(self) -> CRYPT_CTRL {
        unsafe { <CRYPT_CTRL>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - core0_trace read/write control register"]
    #[inline(always)]
    pub const fn core0_trace_ctrl(self) -> CORE0_TRACE_CTRL {
        unsafe { <CORE0_TRACE_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - core1_trace read/write control register"]
    #[inline(always)]
    pub const fn core1_trace_ctrl(self) -> CORE1_TRACE_CTRL {
        unsafe { <CORE1_TRACE_CTRL>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - cpu_bus_monitor read/write control register"]
    #[inline(always)]
    pub const fn cpu_bus_monitor_ctrl(self) -> CPU_BUS_MONITOR_CTRL {
        unsafe { <CPU_BUS_MONITOR_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - intpri_reg read/write control register"]
    #[inline(always)]
    pub const fn intpri_reg_ctrl(self) -> INTPRI_REG_CTRL {
        unsafe { <INTPRI_REG_CTRL>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - cache_cfg read/write control register"]
    #[inline(always)]
    pub const fn cache_cfg_ctrl(self) -> CACHE_CFG_CTRL {
        unsafe { <CACHE_CFG_CTRL>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - modem read/write control register"]
    #[inline(always)]
    pub const fn modem_ctrl(self) -> MODEM_CTRL {
        unsafe { <MODEM_CTRL>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - zero_det read/write control register"]
    #[inline(always)]
    pub const fn zero_det_ctrl(self) -> ZERO_DET_CTRL {
        unsafe { <ZERO_DET_CTRL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0xff0 - Clock gating register"]
    #[inline(always)]
    pub const fn bus_err_conf(self) -> BUS_ERR_CONF {
        unsafe { <BUS_ERR_CONF>::from_ptr(self.ptr.wrapping_add(4080).cast()) }
    }
    #[doc = "0xff8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(4088).cast()) }
    }
    #[doc = "0xffc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "TEE mode control register\n\nRead-write, reset value `0`. Fields: [`R`](m_mode_ctrl::R), [`W`](m_mode_ctrl::W)."]
pub type M_MODE_CTRL = crate::Reg<m_mode_ctrl::M_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m_mode_ctrl;
#[doc = "gpspi0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](gpspi0_ctrl::R), [`W`](gpspi0_ctrl::W)."]
pub type GPSPI0_CTRL = crate::Reg<gpspi0_ctrl::GPSPI0_CTRL_SPEC>;
#[doc = "gpspi0 read/write control register"]
pub mod gpspi0_ctrl;
#[doc = "gpspi1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](gpspi1_ctrl::R), [`W`](gpspi1_ctrl::W)."]
pub type GPSPI1_CTRL = crate::Reg<gpspi1_ctrl::GPSPI1_CTRL_SPEC>;
#[doc = "gpspi1 read/write control register"]
pub mod gpspi1_ctrl;
#[doc = "uart0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](uart0_ctrl::R), [`W`](uart0_ctrl::W)."]
pub type UART0_CTRL = crate::Reg<uart0_ctrl::UART0_CTRL_SPEC>;
#[doc = "uart0 read/write control register"]
pub mod uart0_ctrl;
#[doc = "uart1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](uart1_ctrl::R), [`W`](uart1_ctrl::W)."]
pub type UART1_CTRL = crate::Reg<uart1_ctrl::UART1_CTRL_SPEC>;
#[doc = "uart1 read/write control register"]
pub mod uart1_ctrl;
#[doc = "uhci read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](uhci_ctrl::R), [`W`](uhci_ctrl::W)."]
pub type UHCI_CTRL = crate::Reg<uhci_ctrl::UHCI_CTRL_SPEC>;
#[doc = "uhci read/write control register"]
pub mod uhci_ctrl;
#[doc = "i2c0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](i2c0_ctrl::R), [`W`](i2c0_ctrl::W)."]
pub type I2C0_CTRL = crate::Reg<i2c0_ctrl::I2C0_CTRL_SPEC>;
#[doc = "i2c0 read/write control register"]
pub mod i2c0_ctrl;
#[doc = "i2c1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](i2c1_ctrl::R), [`W`](i2c1_ctrl::W)."]
pub type I2C1_CTRL = crate::Reg<i2c1_ctrl::I2C1_CTRL_SPEC>;
#[doc = "i2c1 read/write control register"]
pub mod i2c1_ctrl;
#[doc = "i2s read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](i2s_ctrl::R), [`W`](i2s_ctrl::W)."]
pub type I2S_CTRL = crate::Reg<i2s_ctrl::I2S_CTRL_SPEC>;
#[doc = "i2s read/write control register"]
pub mod i2s_ctrl;
#[doc = "parl_io read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](parl_io_ctrl::R), [`W`](parl_io_ctrl::W)."]
pub type PARL_IO_CTRL = crate::Reg<parl_io_ctrl::PARL_IO_CTRL_SPEC>;
#[doc = "parl_io read/write control register"]
pub mod parl_io_ctrl;
#[doc = "pwm0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pwm0_ctrl::R), [`W`](pwm0_ctrl::W)."]
pub type PWM0_CTRL = crate::Reg<pwm0_ctrl::PWM0_CTRL_SPEC>;
#[doc = "pwm0 read/write control register"]
pub mod pwm0_ctrl;
#[doc = "pwm1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pwm1_ctrl::R), [`W`](pwm1_ctrl::W)."]
pub type PWM1_CTRL = crate::Reg<pwm1_ctrl::PWM1_CTRL_SPEC>;
#[doc = "pwm1 read/write control register"]
pub mod pwm1_ctrl;
#[doc = "ledc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](ledc_ctrl::R), [`W`](ledc_ctrl::W)."]
pub type LEDC_CTRL = crate::Reg<ledc_ctrl::LEDC_CTRL_SPEC>;
#[doc = "ledc read/write control register"]
pub mod ledc_ctrl;
#[doc = "can read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](can_ctrl::R), [`W`](can_ctrl::W)."]
pub type CAN_CTRL = crate::Reg<can_ctrl::CAN_CTRL_SPEC>;
#[doc = "can read/write control register"]
pub mod can_ctrl;
#[doc = "usb_serial_jtag read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](usb_serial_jtag_ctrl::R), [`W`](usb_serial_jtag_ctrl::W)."]
pub type USB_SERIAL_JTAG_CTRL = crate::Reg<usb_serial_jtag_ctrl::USB_SERIAL_JTAG_CTRL_SPEC>;
#[doc = "usb_serial_jtag read/write control register"]
pub mod usb_serial_jtag_ctrl;
#[doc = "rmt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](rmt_ctrl::R), [`W`](rmt_ctrl::W)."]
pub type RMT_CTRL = crate::Reg<rmt_ctrl::RMT_CTRL_SPEC>;
#[doc = "rmt read/write control register"]
pub mod rmt_ctrl;
#[doc = "gdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](gdma_ctrl::R), [`W`](gdma_ctrl::W)."]
pub type GDMA_CTRL = crate::Reg<gdma_ctrl::GDMA_CTRL_SPEC>;
#[doc = "gdma read/write control register"]
pub mod gdma_ctrl;
#[doc = "regdma read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](regdma_ctrl::R), [`W`](regdma_ctrl::W)."]
pub type REGDMA_CTRL = crate::Reg<regdma_ctrl::REGDMA_CTRL_SPEC>;
#[doc = "regdma read/write control register"]
pub mod regdma_ctrl;
#[doc = "etm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](etm_ctrl::R), [`W`](etm_ctrl::W)."]
pub type ETM_CTRL = crate::Reg<etm_ctrl::ETM_CTRL_SPEC>;
#[doc = "etm read/write control register"]
pub mod etm_ctrl;
#[doc = "intmtx_core0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](intmtx_core0_ctrl::R), [`W`](intmtx_core0_ctrl::W)."]
pub type INTMTX_CORE0_CTRL = crate::Reg<intmtx_core0_ctrl::INTMTX_CORE0_CTRL_SPEC>;
#[doc = "intmtx_core0 read/write control register"]
pub mod intmtx_core0_ctrl;
#[doc = "intmtx_core1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](intmtx_core1_ctrl::R), [`W`](intmtx_core1_ctrl::W)."]
pub type INTMTX_CORE1_CTRL = crate::Reg<intmtx_core1_ctrl::INTMTX_CORE1_CTRL_SPEC>;
#[doc = "intmtx_core1 read/write control register"]
pub mod intmtx_core1_ctrl;
#[doc = "apb_adc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](apb_adc_ctrl::R), [`W`](apb_adc_ctrl::W)."]
pub type APB_ADC_CTRL = crate::Reg<apb_adc_ctrl::APB_ADC_CTRL_SPEC>;
#[doc = "apb_adc read/write control register"]
pub mod apb_adc_ctrl;
#[doc = "timergroup0 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](timergroup0_ctrl::R), [`W`](timergroup0_ctrl::W)."]
pub type TIMERGROUP0_CTRL = crate::Reg<timergroup0_ctrl::TIMERGROUP0_CTRL_SPEC>;
#[doc = "timergroup0 read/write control register"]
pub mod timergroup0_ctrl;
#[doc = "timergroup1 read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](timergroup1_ctrl::R), [`W`](timergroup1_ctrl::W)."]
pub type TIMERGROUP1_CTRL = crate::Reg<timergroup1_ctrl::TIMERGROUP1_CTRL_SPEC>;
#[doc = "timergroup1 read/write control register"]
pub mod timergroup1_ctrl;
#[doc = "systimer read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](systimer_ctrl::R), [`W`](systimer_ctrl::W)."]
pub type SYSTIMER_CTRL = crate::Reg<systimer_ctrl::SYSTIMER_CTRL_SPEC>;
#[doc = "systimer read/write control register"]
pub mod systimer_ctrl;
#[doc = "misc read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](misc_ctrl::R), [`W`](misc_ctrl::W)."]
pub type MISC_CTRL = crate::Reg<misc_ctrl::MISC_CTRL_SPEC>;
#[doc = "misc read/write control register"]
pub mod misc_ctrl;
#[doc = "src read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](src_ctrl::R), [`W`](src_ctrl::W)."]
pub type SRC_CTRL = crate::Reg<src_ctrl::SRC_CTRL_SPEC>;
#[doc = "src read/write control register"]
pub mod src_ctrl;
#[doc = "usb_otg_fs_core read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](usb_otg_fs_core_ctrl::R), [`W`](usb_otg_fs_core_ctrl::W)."]
pub type USB_OTG_FS_CORE_CTRL = crate::Reg<usb_otg_fs_core_ctrl::USB_OTG_FS_CORE_CTRL_SPEC>;
#[doc = "usb_otg_fs_core read/write control register"]
pub mod usb_otg_fs_core_ctrl;
#[doc = "usb_otg_fs_phy read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](usb_otg_fs_phy_ctrl::R), [`W`](usb_otg_fs_phy_ctrl::W)."]
pub type USB_OTG_FS_PHY_CTRL = crate::Reg<usb_otg_fs_phy_ctrl::USB_OTG_FS_PHY_CTRL_SPEC>;
#[doc = "usb_otg_fs_phy read/write control register"]
pub mod usb_otg_fs_phy_ctrl;
#[doc = "pvt_monitor read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pvt_monitor_ctrl::R), [`W`](pvt_monitor_ctrl::W)."]
pub type PVT_MONITOR_CTRL = crate::Reg<pvt_monitor_ctrl::PVT_MONITOR_CTRL_SPEC>;
#[doc = "pvt_monitor read/write control register"]
pub mod pvt_monitor_ctrl;
#[doc = "pcnt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pcnt_ctrl::R), [`W`](pcnt_ctrl::W)."]
pub type PCNT_CTRL = crate::Reg<pcnt_ctrl::PCNT_CTRL_SPEC>;
#[doc = "pcnt read/write control register"]
pub mod pcnt_ctrl;
#[doc = "iomux read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](iomux_ctrl::R), [`W`](iomux_ctrl::W)."]
pub type IOMUX_CTRL = crate::Reg<iomux_ctrl::IOMUX_CTRL_SPEC>;
#[doc = "iomux read/write control register"]
pub mod iomux_ctrl;
#[doc = "psram_mem_monitor read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](psram_mem_monitor_ctrl::R), [`W`](psram_mem_monitor_ctrl::W)."]
pub type PSRAM_MEM_MONITOR_CTRL = crate::Reg<psram_mem_monitor_ctrl::PSRAM_MEM_MONITOR_CTRL_SPEC>;
#[doc = "psram_mem_monitor read/write control register"]
pub mod psram_mem_monitor_ctrl;
#[doc = "mem_acs_monitor read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](mem_acs_monitor_ctrl::R), [`W`](mem_acs_monitor_ctrl::W)."]
pub type MEM_ACS_MONITOR_CTRL = crate::Reg<mem_acs_monitor_ctrl::MEM_ACS_MONITOR_CTRL_SPEC>;
#[doc = "mem_acs_monitor read/write control register"]
pub mod mem_acs_monitor_ctrl;
#[doc = "hp_system_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_system_reg_ctrl::R), [`W`](hp_system_reg_ctrl::W)."]
pub type HP_SYSTEM_REG_CTRL = crate::Reg<hp_system_reg_ctrl::HP_SYSTEM_REG_CTRL_SPEC>;
#[doc = "hp_system_reg read/write control register"]
pub mod hp_system_reg_ctrl;
#[doc = "pcr_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](pcr_reg_ctrl::R), [`W`](pcr_reg_ctrl::W)."]
pub type PCR_REG_CTRL = crate::Reg<pcr_reg_ctrl::PCR_REG_CTRL_SPEC>;
#[doc = "pcr_reg read/write control register"]
pub mod pcr_reg_ctrl;
#[doc = "mspi read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](mspi_ctrl::R), [`W`](mspi_ctrl::W)."]
pub type MSPI_CTRL = crate::Reg<mspi_ctrl::MSPI_CTRL_SPEC>;
#[doc = "mspi read/write control register"]
pub mod mspi_ctrl;
#[doc = "hp_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_apm_ctrl::R), [`W`](hp_apm_ctrl::W)."]
pub type HP_APM_CTRL = crate::Reg<hp_apm_ctrl::HP_APM_CTRL_SPEC>;
#[doc = "hp_apm read/write control register"]
pub mod hp_apm_ctrl;
#[doc = "hp_mem_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](hp_mem_apm_ctrl::R), [`W`](hp_mem_apm_ctrl::W)."]
pub type HP_MEM_APM_CTRL = crate::Reg<hp_mem_apm_ctrl::HP_MEM_APM_CTRL_SPEC>;
#[doc = "hp_mem_apm read/write control register"]
pub mod hp_mem_apm_ctrl;
#[doc = "cpu_apm read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cpu_apm_ctrl::R), [`W`](cpu_apm_ctrl::W)."]
pub type CPU_APM_CTRL = crate::Reg<cpu_apm_ctrl::CPU_APM_CTRL_SPEC>;
#[doc = "cpu_apm read/write control register"]
pub mod cpu_apm_ctrl;
#[doc = "tee read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](tee_ctrl::R), [`W`](tee_ctrl::W)."]
pub type TEE_CTRL = crate::Reg<tee_ctrl::TEE_CTRL_SPEC>;
#[doc = "tee read/write control register"]
pub mod tee_ctrl;
#[doc = "crypt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](km_ctrl::R), [`W`](km_ctrl::W)."]
pub type KM_CTRL = crate::Reg<km_ctrl::KM_CTRL_SPEC>;
#[doc = "crypt read/write control register"]
pub mod km_ctrl;
#[doc = "crypt read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](crypt_ctrl::R), [`W`](crypt_ctrl::W)."]
pub type CRYPT_CTRL = crate::Reg<crypt_ctrl::CRYPT_CTRL_SPEC>;
#[doc = "crypt read/write control register"]
pub mod crypt_ctrl;
#[doc = "core0_trace read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](core0_trace_ctrl::R), [`W`](core0_trace_ctrl::W)."]
pub type CORE0_TRACE_CTRL = crate::Reg<core0_trace_ctrl::CORE0_TRACE_CTRL_SPEC>;
#[doc = "core0_trace read/write control register"]
pub mod core0_trace_ctrl;
#[doc = "core1_trace read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](core1_trace_ctrl::R), [`W`](core1_trace_ctrl::W)."]
pub type CORE1_TRACE_CTRL = crate::Reg<core1_trace_ctrl::CORE1_TRACE_CTRL_SPEC>;
#[doc = "core1_trace read/write control register"]
pub mod core1_trace_ctrl;
#[doc = "cpu_bus_monitor read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cpu_bus_monitor_ctrl::R), [`W`](cpu_bus_monitor_ctrl::W)."]
pub type CPU_BUS_MONITOR_CTRL = crate::Reg<cpu_bus_monitor_ctrl::CPU_BUS_MONITOR_CTRL_SPEC>;
#[doc = "cpu_bus_monitor read/write control register"]
pub mod cpu_bus_monitor_ctrl;
#[doc = "intpri_reg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](intpri_reg_ctrl::R), [`W`](intpri_reg_ctrl::W)."]
pub type INTPRI_REG_CTRL = crate::Reg<intpri_reg_ctrl::INTPRI_REG_CTRL_SPEC>;
#[doc = "intpri_reg read/write control register"]
pub mod intpri_reg_ctrl;
#[doc = "cache_cfg read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](cache_cfg_ctrl::R), [`W`](cache_cfg_ctrl::W)."]
pub type CACHE_CFG_CTRL = crate::Reg<cache_cfg_ctrl::CACHE_CFG_CTRL_SPEC>;
#[doc = "cache_cfg read/write control register"]
pub mod cache_cfg_ctrl;
#[doc = "modem read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](modem_ctrl::R), [`W`](modem_ctrl::W)."]
pub type MODEM_CTRL = crate::Reg<modem_ctrl::MODEM_CTRL_SPEC>;
#[doc = "modem read/write control register"]
pub mod modem_ctrl;
#[doc = "zero_det read/write control register\n\nRead-write, reset value `0x11`. Fields: [`R`](zero_det_ctrl::R), [`W`](zero_det_ctrl::W)."]
pub type ZERO_DET_CTRL = crate::Reg<zero_det_ctrl::ZERO_DET_CTRL_SPEC>;
#[doc = "zero_det read/write control register"]
pub mod zero_det_ctrl;
#[doc = "Clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](bus_err_conf::R), [`W`](bus_err_conf::W)."]
pub type BUS_ERR_CONF = crate::Reg<bus_err_conf::BUS_ERR_CONF_SPEC>;
#[doc = "Clock gating register"]
pub mod bus_err_conf;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
